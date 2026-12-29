# Python コーディング規約

[Google Python Style Guide](https://google.github.io/styleguide/pyguide.html) と [PEP 8](https://peps.python.org/pep-0008/) に合わせる。2つが違うときは、Google に合わせる。

コメントだけは、Rust や TypeScript と同じ独自の規約にし、ツールが読むものだけを書けるようにする。ガイドは、公開するものの docstring を求めている。

## ガイドの項目と検査

[`ruff` のルール](../crates/tools/src/python/ruff.toml)は、ガイドに根拠があるものだけを選ぶ。ガイドが許している書き方まで禁止するルールは使わない。例外は、`async` 関数を止める処理を見つける `ASYNC2` で、ガイドにはないが、書き方ではなく不具合のため使う。

| ガイドの項目                                                                                                                                                           | 検査                                                                                                                                                                  |
| ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [2.1 Lint](https://google.github.io/styleguide/pyguide.html#21-lint)                                                                                                   | `ruff` の `A`、`ARG`、`B`、`F`、`PLC`、`PLE`、`PLW`、`T100`、`UP025`（Google の [`pylintrc`](https://google.github.io/styleguide/pylintrc) で有効な検査に当たるもの） |
| [2.2 Imports](https://google.github.io/styleguide/pyguide.html#22-imports)                                                                                             | [`imported-member`](#imported-member)、`F403`、`TID252`                                                                                                               |
| [2.3 Packages](https://google.github.io/styleguide/pyguide.html#23-packages)                                                                                           | `reportImplicitRelativeImport`                                                                                                                                        |
| [2.4 Exceptions](https://google.github.io/styleguide/pyguide.html#24-exceptions)                                                                                       | `B904`、`E722`、`N818`、`S110`、`S112`、`TRY002`、`TRY203`                                                                                                            |
| [2.7 Comprehensions](https://google.github.io/styleguide/pyguide.html#27-comprehensions--generator-expressions)                                                        | [`nested-comprehension`](#nested-comprehension)                                                                                                                       |
| [2.8 Default Iterators](https://google.github.io/styleguide/pyguide.html#28-default-iterators-and-operators)                                                           | `FURB129`、`SIM118`                                                                                                                                                   |
| [2.10 Lambda Functions](https://google.github.io/styleguide/pyguide.html#210-lambda-functions)                                                                         | `C417`、`E731`                                                                                                                                                        |
| [2.12 Default Argument Values](https://google.github.io/styleguide/pyguide.html#212-default-argument-values)                                                           | `B006`、`B008`                                                                                                                                                        |
| [2.14 True/False Evaluations](https://google.github.io/styleguide/pyguide.html#214-truefalse-evaluations)                                                              | `E711`、`E712`、`PLC1802`                                                                                                                                             |
| [2.17 Decorators](https://google.github.io/styleguide/pyguide.html#217-function-and-method-decorators)                                                                 | [`static-method`](#static-method)                                                                                                                                     |
| [2.19 Power Features](https://google.github.io/styleguide/pyguide.html#219-power-features)                                                                             | `B009`、`B010`、`S102`、`S307`                                                                                                                                        |
| [3.1 Semicolons](https://google.github.io/styleguide/pyguide.html#31-semicolons) から [3.6 Whitespace](https://google.github.io/styleguide/pyguide.html#36-whitespace) | `ruff format`（1行80文字、引用符は `"`）。整形で短くできない行は、ガイドと同じく許す                                                                                  |
| [3.10.1 Logging](https://google.github.io/styleguide/pyguide.html#3101-logging)                                                                                        | `G001` から `G004`                                                                                                                                                    |
| [3.13 Imports formatting](https://google.github.io/styleguide/pyguide.html#313-imports-formatting)                                                                     | `E401`、`E402`、`I001`、`PLC0415`                                                                                                                                     |
| [3.16 Naming](https://google.github.io/styleguide/pyguide.html#316-naming)                                                                                             | `E741`、`N`、`SLF001`                                                                                                                                                 |
| [3.19 Type Annotations](https://google.github.io/styleguide/pyguide.html#319-type-annotations)                                                                         | [`unannotated-parameter`](#unannotated-parameter)、`ANN201`、`RUF013`、`RUF036`、`UP006`、`UP019`、`UP035`、`basedpyright`（`reportMissingTypeArgument` を足す）      |
| [PEP 8](https://peps.python.org/pep-0008/#programming-recommendations)                                                                                                 | `B012`、`E713`、`E714`、`E721`、`RET502`、`W291`、`W293`、`W605`                                                                                                      |

テストコード（`test` か `tests` のフォルダにあるファイルと、`test_*.py`、`*_test.py`、`conftest.py`）では、公開する関数の型注釈と、`_` で始まる名前の `SLF001` を検査しない。

## `ruff` と `basedpyright` にない規約

<table>
<tr><th>規約</th><th>内容</th><th>根拠</th></tr>
<tr><td><a href="#comment"><code>comment</code></a></td><td>コメントと docstring を書かず、名前とコードで伝える。書けるのは、1行目の <code>#!</code> と、スクリプトの依存を書く <code># /// script</code> から <code># ///</code> までだけ。</td><td>独自</td></tr>
<tr><td><a href="#imported-member"><code>imported-member</code></a></td><td>クラス、関数、定数をインポートせず、モジュールをインポートして <code>モジュール.名前</code> と書く。<code>collections.abc</code>、<code>typing</code>、<code>typing_extensions</code> は除く。</td><td><a href="https://google.github.io/styleguide/pyguide.html#22-imports">Google Python Style Guide</a></td></tr>
<tr><td><a href="#nested-comprehension"><code>nested-comprehension</code></a></td><td>内包表記の <code>for</code> と <code>if</code> は、1つずつまでにする。</td><td><a href="https://google.github.io/styleguide/pyguide.html#27-comprehensions--generator-expressions">Google Python Style Guide</a></td></tr>
<tr><td><a href="#static-method"><code>static-method</code></a></td><td><code>staticmethod</code> を使わず、モジュールの関数にする。ライブラリのメソッドを上書きするために必要なときは、<code>override</code> も付ける。</td><td><a href="https://google.github.io/styleguide/pyguide.html#217-function-and-method-decorators">Google Python Style Guide</a></td></tr>
<tr><td><a href="#unannotated-parameter"><code>unannotated-parameter</code></a></td><td>公開する関数とメソッドの引数には、型を書く。テストコードは除く。</td><td><a href="https://google.github.io/styleguide/pyguide.html#3191-general-rules">Google Python Style Guide</a></td></tr>
</table>

### comment

コメントと docstring を書かず、名前とコードで伝える。書けるのは、1行目の `#!` と、スクリプトの依存を書く `# /// script` から `# ///` までだけ。

悪い例:

```python
import math


def area(radius: float) -> float:
    """半径から面積を求める。"""
    # 円周率を掛ける
    return radius * radius * math.pi
```

良い例:

```python
#!/usr/bin/env python3
import math


def circle_area(radius: float) -> float:
    return radius * radius * math.pi
```

### imported-member

クラス、関数、定数をインポートせず、モジュールをインポートして `モジュール.名前` と書く。`collections.abc`、`typing`、`typing_extensions` は除く。

悪い例:

```python
from pathlib import Path


def read_all(paths: list[Path]) -> list[str]:
    return [path.read_text() for path in paths]
```

良い例:

```python
import pathlib
from collections.abc import Sequence


def read_all(paths: Sequence[pathlib.Path]) -> list[str]:
    return [path.read_text() for path in paths]
```

### nested-comprehension

内包表記の `for` と `if` は、1つずつまでにする。

悪い例:

```python
def list_words(lines: list[str]) -> list[str]:
    return [word for line in lines for word in line.split()]
```

良い例:

```python
def list_words(lines: list[str]) -> list[str]:
    words: list[str] = []
    for line in lines:
        words.extend(line.split())
    return words
```

### static-method

`staticmethod` を使わず、モジュールの関数にする。ライブラリのメソッドを上書きするために必要なときは、`override` も付ける。

悪い例:

```python
class Circle:
    @staticmethod
    def area(radius: float) -> float:
        return radius * radius * 3.14
```

良い例:

```python
def circle_area(radius: float) -> float:
    return radius * radius * 3.14
```

### unannotated-parameter

公開する関数とメソッドの引数には、型を書く。テストコードは除く。

悪い例:

```python
def circle_area(radius) -> float:
    return radius * radius * 3.14
```

良い例:

```python
def circle_area(radius: float) -> float:
    return _square(radius) * 3.14


def _square(value):
    return value * value
```
