import ast
import collections
from collections.abc import Iterable, Iterator
import dataclasses
import functools
import importlib
import importlib.machinery
import importlib.util
import io
import pathlib
import re
import sys
import tokenize
import types
from typing import TypeAlias
import warnings

COMMENT = "comment"
IMPORTED_MEMBER = "imported-member"
NESTED_COMPREHENSION = "nested-comprehension"
STATIC_METHOD = "static-method"
UNANNOTATED_PARAMETER = "unannotated-parameter"

_MESSAGES = {
    COMMENT: "コメントは禁止です。削除してください。",
    IMPORTED_MEMBER: (
        "モジュールの中身をインポートしています。"
        "モジュールをインポートしてください。"
    ),
    NESTED_COMPREHENSION: (
        "内包表記に `for` か `if` が2つ以上あります。`for` 文で書いてください。"
    ),
    STATIC_METHOD: (
        "`staticmethod` は禁止です。モジュールの関数にしてください。"
    ),
    UNANNOTATED_PARAMETER: (
        "公開する関数の引数に、型がありません。型を書いてください。"
    ),
}

_MODULES_WITH_IMPORTABLE_MEMBERS = {
    "__future__",
    "collections.abc",
    "typing",
    "typing_extensions",
}

_TEST_FILE = re.compile(
    r"(.*/)?(tests?/.*|test_[^/]*|[^/]*_test|conftest)\.pyi?"
)

_SCRIPT_DEPENDENCIES = re.compile(
    r"^# /// script\n(?:#(?: .*)?\n)+?# ///$", re.MULTILINE
)

_Located: TypeAlias = ast.stmt | ast.expr | ast.alias | ast.arg

_FUNCTIONS = (ast.FunctionDef, ast.AsyncFunctionDef)

_COMPREHENSIONS = (ast.ListComp, ast.SetComp, ast.DictComp, ast.GeneratorExp)


@dataclasses.dataclass(frozen=True, order=True)
class Violation:
    line: int
    column: int
    convention: str

    def __str__(self) -> str:
        message = _MESSAGES[self.convention]
        return f"{self.line}:{self.column}: {self.convention}: {message}"


@dataclasses.dataclass(frozen=True)
class _ImportedName:
    module: str
    name: str


def find_violations(source: str, *, is_test: bool = False) -> list[Violation]:
    try:
        tree = ast.parse(source)
    except (SyntaxError, ValueError):
        return []
    violations = list(_find_comments(source))
    broken: list[tuple[_Located, str]] = []
    for node in ast.walk(tree):
        broken.extend(_check(node))
    if not is_test:
        parameters = _list_unannotated_parameters(tree.body)
        broken.extend((node, UNANNOTATED_PARAMETER) for node in parameters)
    lines = source.split("\n")
    for node, convention in broken:
        before = lines[node.lineno - 1].encode()[: node.col_offset].decode()
        violations.append(Violation(node.lineno, len(before) + 1, convention))
    return sorted(violations)


def _find_comments(source: str) -> Iterator[Violation]:
    block = _SCRIPT_DEPENDENCIES.search(source)
    script_lines = range(0)
    if block is not None:
        first = source.count("\n", 0, block.start()) + 1
        script_lines = range(first, first + block.group().count("\n") + 1)
    for token in tokenize.generate_tokens(io.StringIO(source).readline):
        line, column = token.start
        is_shebang = line == 1 and token.string.startswith("#!")
        is_for_tools = is_shebang or line in script_lines
        if token.type == tokenize.COMMENT and not is_for_tools:
            yield Violation(line, column + 1, COMMENT)


def _check(node: ast.AST) -> Iterator[tuple[_Located, str]]:
    if isinstance(node, ast.Expr) and _is_text(node.value):
        yield node, COMMENT
    elif isinstance(node, ast.ImportFrom):
        for alias in node.names:
            if _imports_member(node, alias.name):
                yield alias, IMPORTED_MEMBER
    elif isinstance(node, _COMPREHENSIONS):
        clauses = node.generators
        if len(clauses) > 1 or len(clauses[0].ifs) > 1:
            yield node, NESTED_COMPREHENSION
    elif isinstance(node, _FUNCTIONS):
        names = [ast.unparse(name) for name in node.decorator_list]
        is_override = any(name.endswith("override") for name in names)
        if "staticmethod" in names and not is_override:
            yield node, STATIC_METHOD


def _is_text(value: ast.expr) -> bool:
    is_plain = isinstance(value, ast.Constant) and isinstance(value.value, str)
    return is_plain or isinstance(value, ast.JoinedStr)


def _list_unannotated_parameters(
    body: Iterable[ast.stmt], *, is_class: bool = False
) -> Iterator[ast.arg]:
    for node in body:
        if not isinstance(node, (*_FUNCTIONS, ast.ClassDef)):
            continue
        is_special = node.name.startswith("__") and node.name.endswith("__")
        if node.name.startswith("_") and not is_special:
            continue
        if isinstance(node, ast.ClassDef):
            yield from _list_unannotated_parameters(node.body, is_class=True)
            continue
        written = node.args
        positional = [*written.posonlyargs, *written.args]
        if is_class:
            positional = positional[1:]
        others = [written.vararg, *written.kwonlyargs, written.kwarg]
        for parameter in [*positional, *others]:
            if parameter is not None and parameter.annotation is None:
                yield parameter


def _imports_member(statement: ast.ImportFrom, name: str) -> bool:
    module = statement.module
    if module is None or statement.level > 0:
        return False
    if module in _MODULES_WITH_IMPORTABLE_MEMBERS:
        return False
    imported = _ImportedName(module, name)
    followed: set[_ImportedName] = set()
    while imported not in followed:
        followed.add(imported)
        module, name = imported.module, imported.name
        if module.split(".")[0] in sys.stdlib_module_names:
            return _is_member_of_standard_library(module, name)
        if _find_spec(f"{module}.{name}") is not None:
            return False
        definitions = _read_definitions(module)
        if name not in definitions:
            return False
        source = definitions[name]
        if source is None:
            return True
        imported = source
    return False


def _is_member_of_standard_library(module: str, name: str) -> bool:
    try:
        importlib.import_module(f"{module}.{name}")
    except ImportError:
        pass
    else:
        return False
    try:
        member = getattr(importlib.import_module(module), name)
    except (AttributeError, ImportError):
        return False
    return not isinstance(member, types.ModuleType)


@functools.cache
def _find_spec(module: str) -> importlib.machinery.ModuleSpec | None:
    parent, _, _ = module.rpartition(".")
    if parent:
        package = _find_spec(parent)
        if package is None or package.submodule_search_locations is None:
            return None
        if parent not in sys.modules:
            sys.modules[parent] = importlib.util.module_from_spec(package)
    try:
        return importlib.util.find_spec(module)
    except (ImportError, ValueError):
        return None


@functools.cache
def _read_definitions(module: str) -> dict[str, _ImportedName | None]:
    spec = _find_spec(module)
    if spec is None or spec.origin is None or not spec.origin.endswith(".py"):
        return {}
    try:
        tree = ast.parse(_read(pathlib.Path(spec.origin)))
    except (OSError, SyntaxError, ValueError):
        return {}
    definitions: dict[str, _ImportedName | None] = {}
    nodes = collections.deque[ast.AST]([tree])
    while nodes:
        node = nodes.popleft()
        if isinstance(node, (*_FUNCTIONS, ast.ClassDef)):
            definitions[node.name] = None
        elif isinstance(node, ast.Name) and isinstance(node.ctx, ast.Store):
            definitions[node.id] = None
        elif isinstance(node, ast.ImportFrom):
            path = "." * node.level + (node.module or "")
            try:
                source = importlib.util.resolve_name(path, spec.parent)
            except ImportError:
                continue
            for alias in node.names:
                imported = _ImportedName(source, alias.name)
                definitions[alias.asname or alias.name] = imported
        else:
            nodes.extend(ast.iter_child_nodes(node))
    return definitions


def _read(path: pathlib.Path) -> str:
    with tokenize.open(path) as file:
        return file.read()


def main() -> None:
    warnings.simplefilter("ignore")
    sys.path[:1] = [".", "src"]
    file_list, project = sys.argv[1:]
    is_correct = True
    for path in pathlib.Path(file_list).read_text("utf-8").splitlines():
        if path.endswith(".ipynb"):
            continue
        try:
            source = _read(pathlib.Path(path))
        except (SyntaxError, ValueError):
            continue
        shown_path = pathlib.PurePath(project, path).as_posix()
        is_test = _TEST_FILE.fullmatch(shown_path) is not None
        for violation in find_violations(source, is_test=is_test):
            print(f"{shown_path}:{violation}")
            is_correct = False
    if not is_correct:
        sys.exit(1)


if __name__ == "__main__":
    main()
