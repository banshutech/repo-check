import html
import pathlib
import re

import pytest

import conventions

_DOCUMENT = (
    pathlib.Path(__file__).parents[2] / "docs" / "python-conventions.md"
).read_text("utf-8")

_SECTIONS = {
    section.split("\n", 1)[0]: section
    for section in _DOCUMENT.split("\n### ")[1:]
}


def _read_example(section: str, title: str) -> str:
    _, _, block = section.partition(f"\n{title}:\n\n```python\n")
    code, _, _ = block.partition("```\n")
    assert code, title
    return code


def _find(source: str) -> list[str]:
    violations = conventions.find_violations(source)
    return [f"{found.line}:{found.convention}" for found in violations]


def test_every_convention_has_a_section_and_a_row() -> None:
    assert list(_SECTIONS) == [
        conventions.COMMENT,
        conventions.IMPORTED_MEMBER,
        conventions.NESTED_COMPREHENSION,
        conventions.STATIC_METHOD,
        conventions.UNANNOTATED_PARAMETER,
    ]
    rows = re.findall(
        r'<tr><td><a href="#(.+?)"><code>\1</code></a></td><td>(.+?)</td>',
        _DOCUMENT,
    )
    assert len(rows) == len(_SECTIONS)
    for name, content in rows:
        summary = _SECTIONS[name].split("\n")[2]
        assert html.unescape(re.sub("</?code>", "`", content)) == summary


@pytest.mark.parametrize("name", _SECTIONS)
def test_bad_example_breaks_only_its_convention(name: str) -> None:
    source = _read_example(_SECTIONS[name], "悪い例")
    broken = {
        violation.convention
        for violation in conventions.find_violations(source)
    }
    assert broken == {name}


@pytest.mark.parametrize("name", _SECTIONS)
def test_good_example_follows_every_convention(name: str) -> None:
    source = _read_example(_SECTIONS[name], "良い例")
    assert conventions.find_violations(source) == []


def test_every_kind_of_comment_is_reported() -> None:
    source = (
        '"""module"""\n'
        "x = 1  # trailing\n"
        '"""after a variable"""\n'
        "class A:\n"
        "    '''class'''\n"
        "    async def b(self):\n"
        '        f"""function"""\n'
        "#!not on the first line\n"
        "# type: ignore\n"
    )
    lines = [1, 2, 3, 5, 7, 8, 9]
    assert _find(source) == [f"{line}:comment" for line in lines]


def test_text_that_looks_like_a_comment_is_not_reported() -> None:
    source = (
        "#!/usr/bin/env python3\nx = '# a'\ny = f'{x} # b'\nprint('''c''')\n"
    )
    assert _find(source) == []


def test_dependencies_of_a_script_are_not_reported() -> None:
    block = '# /// script\n# dependencies = ["rich"]\n#\n# ///\n'
    assert _find(f"#!/usr/bin/env python3\n{block}# a\n") == ["6:comment"]
    assert _find(f"import rich\n\n{block}") == []
    unclosed = ["1:comment", "2:comment"]
    assert _find("# /// script\n# dependencies = []\n") == unclosed


def test_column_counts_characters() -> None:
    violations = conventions.find_violations(
        "あ = 1; [x for y in z for x in y]"
    )
    assert [violation.column for violation in violations] == [8]


@pytest.mark.parametrize(
    "statement",
    [
        "from os import path",
        "from importlib import util",
        "from concurrent import futures",
        "from sys import no_such_name",
        "from no_such_package import a",
        "from __main__ import a",
        "from . import a",
        "from typing import Any",
        "from __future__ import annotations",
    ],
)
def test_module_or_unknown_name_is_not_reported(statement: str) -> None:
    assert _find(statement) == []


@pytest.mark.parametrize(
    "statement",
    [
        "from os.path import join",
        "from sys import argv",
        "from asyncio import sleep",
        "from importlib import import_module",
        "from _pytest.monkeypatch import MonkeyPatch",
        "from pytest import MonkeyPatch",
    ],
)
def test_member_of_an_installed_module_is_reported(statement: str) -> None:
    assert _find(statement) == ["1:imported-member"]


def test_names_are_followed_through_the_modules_of_the_project(
    tmp_path: pathlib.Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    files = {
        "namespace_a/nested/module.py": "def function(): ...\nVALUE = 1\n",
        "package_a/__init__.py": (
            "from namespace_a.nested import module as shared\n"
            "from .inner import Thing\n"
            "from package_a import loop\n"
            "globals()['lazy'] = 1\n"
        ),
        "package_a/inner.py": "if True:\n    class Thing: ...\n",
        "package_a/broken.py": "def :\n",
        "package_a/misplaced.py": "from ...outside import anything\n",
    }
    for name, text in files.items():
        path = tmp_path / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, "utf-8")
    monkeypatch.syspath_prepend(tmp_path)
    source = (
        "from namespace_a.nested import module\n"
        "from namespace_a.nested.module import function\n"
        "from namespace_a.nested.module import VALUE\n"
        "from package_a import shared\n"
        "from package_a import Thing\n"
        "from package_a import loop\n"
        "from package_a import lazy\n"
        "from package_a.broken import anything\n"
        "from package_a.misplaced import anything\n"
    )
    lines = [2, 3, 5]
    assert _find(source) == [f"{line}:imported-member" for line in lines]


def test_two_conditions_in_a_comprehension_are_reported() -> None:
    assert _find("{x for x in y if x if x > 1}\n") == ["1:nested-comprehension"]
    assert _find("{x: 1 for x in y if x and x > 1}\n") == []


def test_static_method_that_overrides_is_not_reported() -> None:
    source = (
        "class A(B):\n"
        "    @staticmethod\n"
        "    @typing.override\n"
        "    def a(): pass\n"
        "    @staticmethod\n"
        "    def b(): pass\n"
    )
    assert _find(source) == ["6:static-method"]


def test_only_public_parameters_need_a_type() -> None:
    source = (
        "def a(b, *c, d, **e): ...\n"
        "def _f(g): ...\n"
        "class H:\n"
        "    def __init__(self, i): ...\n"
        "    def j(self, k: int): ...\n"
        "    def _l(self, m): ...\n"
        "class _N:\n"
        "    def o(self, p): ...\n"
        "def q():\n"
        "    def r(s): ...\n"
    )
    expected = "unannotated-parameter"
    assert _find(source) == [f"{line}:{expected}" for line in [1, 1, 1, 1, 4]]
    assert conventions.find_violations(source, is_test=True) == []


def test_file_with_a_syntax_error_is_left_to_ruff() -> None:
    assert _find("def :\n# a\n") == []


def test_main_reports_the_path_from_the_repository(
    tmp_path: pathlib.Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    monkeypatch.chdir(tmp_path)
    monkeypatch.setattr("sys.path", ["scripts"])
    monkeypatch.setattr("sys.argv", ["conventions.py", "files.txt", "x y"])
    files = {
        "main_a.py": b"def a(b): ...\r\r\n",
        "a_test.py": b"def a(b): ...\n",
        "tests/b.py": b"def a(b): ...\n# c\n",
        "a.ipynb": b"# a",
        "unreadable.py": b"\xff\n",
        "escape.py": b"a = '\\d'\n",
    }
    pathlib.Path("tests").mkdir()
    for name, content in files.items():
        pathlib.Path(name).write_bytes(content)
    pathlib.Path("files.txt").write_text("\n".join(files), "utf-8")
    with pytest.raises(SystemExit) as stopped:
        conventions.main()
    assert stopped.value.code == 1
    printed = capsys.readouterr().out.splitlines()
    places = [line.rsplit(":", 1)[0] for line in printed]
    assert places == [
        "x y/main_a.py:1:7: unannotated-parameter",
        "x y/tests/b.py:2:1: comment",
    ]
