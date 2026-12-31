# repo-check

リポジトリの検査ツール

## インストール方法

```pwsh
cargo install --locked --git https://github.com/banshutech/repo-check repo-check
cargo install --locked cargo-deny@0.22.3 cargo-machete@0.10.1 rumdl@0.4.4
winget install Gitleaks.Gitleaks rhysd.actionlint koalaman.shellcheck
```

`pyproject.toml` があるリポジトリを検査する場合は、[uv](https://docs.astral.sh/uv/) もインストールし、`ruff`、`basedpyright`、`pytest` をプロジェクトの開発用の依存に追加してください。

```pwsh
winget install astral-sh.uv
uv add --dev ruff basedpyright pytest
```

TypeScript のリポジトリを検査する場合は、[Bun](https://bun.sh/) もインストールし、`typescript`、`oxfmt`、`oxlint`、`oxlint-tsgolint` をプロジェクトの開発用の依存に追加してください。

```pwsh
winget install Oven-sh.Bun
bun add --dev typescript oxfmt oxlint oxlint-tsgolint
```

TypeScript のリポジトリでは、検査の前に `bun install` で依存をインストールしてください。また、`oxfmt` は改行コードが LF であることを検査します。Windows でもファイルが LF でチェックアウトされるように、`.gitattributes` に `* text=auto eol=lf` と書いてください。

`Cargo.lock`、`uv.lock`、`bun.lock` はコミットしてください。

## 使い方

リポジトリのルートで次のコマンドを実行します。設定ファイルはありません。サブモジュールなど、リポジトリの中にある別のリポジトリは検査しません。

```pwsh
repo-check
```

| 終了コード | 意味                                                   |
| ---------- | ------------------------------------------------------ |
| 0          | 成功                                                   |
| 1          | 失敗                                                   |
| 2          | 必要なツールがないなどの理由で、検査を実行できなかった |

GitHub Actions では、次のようなワークフローで実行します。

```yaml
name: CI
on:
  push:
    branches: [main]
  pull_request:
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: banshutech/repo-check@main
      - run: repo-check
```

TypeScript のリポジトリでは、`repo-check` の前に `bun install --frozen-lockfile` を実行してください。

## 検査内容

<table>
<tr><th>検査対象</th><th>検査内容</th><th>ツール</th></tr>
<tr><td>共通</td><td>秘密情報</td><td><code>gitleaks</code></td></tr>
<tr><td rowspan="11">Rust</td><td><a href="docs/rust-conventions.md">コーディング規約</a></td><td><code>repo-check</code></td></tr>
<tr><td><a href="crates/tools/src/rust/rustfmt.rs">整形</a></td><td><code>cargo fmt</code></td></tr>
<tr><td><a href="crates/tools/src/rust/clippy/lints.rs">lint、本番コードの lint</a>、<a href="crates/tools/src/rust/clippy/clippy.toml">使用禁止関数</a></td><td><code>cargo clippy</code></td></tr>
<tr><td><a href="crates/tools/src/rust/clippy/casts.rs">整数の型変換</a></td><td><code>cargo clippy</code></td></tr>
<tr><td>ビルド</td><td><code>cargo build</code></td></tr>
<tr><td>ドキュメント</td><td><code>cargo doc</code></td></tr>
<tr><td>テスト</td><td><code>cargo test</code></td></tr>
<tr><td>脆弱性、<a href="crates/tools/src/rust/cargo_deny/deny.toml">ライセンス、取得元</a></td><td><code>cargo deny</code></td></tr>
<tr><td>未使用の依存</td><td><code>cargo machete</code></td></tr>
<tr><td>未使用の <code>workspace.dependencies</code></td><td><code>cargo deny</code></td></tr>
<tr><td><a href="#リポジトリ固有の検査">リポジトリ固有の検査</a></td><td><code>cargo run</code></td></tr>
<tr><td>Markdown</td><td><a href="docs/md-conventions.md">規約</a></td><td><code>rumdl</code></td></tr>
<tr><td rowspan="2">GitHub Actions</td><td>ワークフロー</td><td><code>actionlint</code>、<code>shellcheck</code></td></tr>
<tr><td><a href="crates/tools/src/disabling_comments.rs">無効化コメント</a></td><td><code>repo-check</code></td></tr>
<tr><td rowspan="5">Python</td><td><a href="docs/python-conventions.md">コーディング規約</a></td><td><code>repo-check</code></td></tr>
<tr><td>整形、<a href="crates/tools/src/python/ruff.toml">lint</a></td><td><code>ruff</code></td></tr>
<tr><td><a href="crates/tools/src/python/basedpyright.json">型</a></td><td><code>basedpyright</code></td></tr>
<tr><td>テスト</td><td><code>pytest</code></td></tr>
<tr><td><a href="crates/tools/src/disabling_comments.rs">無効化コメント</a>（ノートブック）</td><td><code>repo-check</code></td></tr>
<tr><td rowspan="6">TypeScript</td><td><a href="docs/typescript-conventions.md">コーディング規約</a></td><td><code>repo-check</code>、<code>oxlint</code></td></tr>
<tr><td><a href="crates/tools/src/typescript/oxfmt.json">整形</a></td><td><code>oxfmt</code></td></tr>
<tr><td>型</td><td><code>tsc</code></td></tr>
<tr><td><a href="crates/tools/src/typescript/oxlint.json">lint</a></td><td><code>oxlint</code></td></tr>
<tr><td>テスト</td><td><code>bun run test</code></td></tr>
<tr><td><a href="crates/tools/src/disabling_comments.rs">無効化コメント</a></td><td><code>repo-check</code></td></tr>
</table>

- どのリポジトリも同じ設定で検査するため、`rustfmt.toml` や、`pyproject.toml` の `[tool.ruff]` といったリポジトリ側のツールの設定は使いません。
- Python は `pyproject.toml` があるフォルダの中だけを、TypeScript は `bun.lock` があるフォルダの中だけを検査します。
- 過去のコミットに含まれる秘密情報と、JavaScript のコードは検査しません。
- ルートのワークスペースに含まれない Rust のパッケージは、ビルドとテストを実行しません。
- ルートの `rust-toolchain.toml` の `targets` に書いたターゲット向けのコードも、`cargo clippy` で検査します。対象はルートのワークスペースだけで、ビルドとテストは実行しません。
- `thumbv7em-none-eabihf` のように標準ライブラリ（`std`）がないターゲットでは、`#![no_std]` を付けたライブラリだけを検査します。

## リポジトリ固有の検査

repo-check にない検査は、できるだけテストとして書いてください。

組み込み向けのファームウェアのビルドのように、テストでは書きにくい検査は、ルートのワークスペースに `extra-repo-check` という名前のパッケージを置いて書きます。repo-check は、ほかの検査がすべて終わった後に、次のコマンドで実行します。ビルドに失敗した場合は実行しません。

```pwsh
cargo run --package extra-repo-check --all-features --locked
```

終了コードが 0 なら成功、それ以外なら失敗です。リポジトリのファイルは変更せず、問題を見つけたら 0 以外の終了コードで終わってください。`extra-repo-check` のコードも、ほかのパッケージと同じように検査します。

## 開発

次のコマンドで Git のフックを有効にすると、コミットのたびに、手元の `repo-check` コマンドが[自動で再インストール](.githooks/post-commit)されます。PC ごとに一度だけ実行してください。

```pwsh
git config core.hooksPath .githooks
```

rebase と `git pull` の後は自動で再インストールされないため、`git hook run post-commit` を実行してください。

## ライセンス

[GPL-3.0-or-later](LICENSE)
