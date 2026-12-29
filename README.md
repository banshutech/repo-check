# repo-check

リポジトリの検査ツール

## インストール方法

```pwsh
cargo install --locked --git https://github.com/banshutech/repo-check repo-check
cargo install --locked cargo-deny@0.22.3 cargo-machete@0.10.1
winget install Gitleaks.Gitleaks rhysd.actionlint koalaman.shellcheck
```

`pyproject.toml` があるリポジトリを検査するときは、[uv](https://docs.astral.sh/uv/) もインストールしてください。

また、`ruff`、`basedpyright`、`pytest` を、プロジェクトの依存に追加してください。

```pwsh
winget install astral-sh.uv
uv add --dev ruff basedpyright pytest
```

TypeScript のリポジトリを検査するときは、[Bun](https://bun.sh/) をインストールしてください。また、`typescript`、`oxfmt`、`oxlint`、`oxlint-tsgolint` を、プロジェクトの依存に追加してください。

```pwsh
winget install Oven-sh.Bun
bun add --dev typescript oxfmt oxlint oxlint-tsgolint
```

TypeScript の依存は、検査の前に `bun install` でインストールしてください。Windows では、改行を LF にそろえるため、`.gitattributes` に `* text=auto eol=lf` と書いてください。

`Cargo.lock`、`uv.lock`、`bun.lock` は、コミットしておいてください。

## 使い方

リポジトリのルートで以下を実行します。設定ファイルはありません。サブモジュールなど、中にある別のリポジトリは検査しません。

```pwsh
repo-check
```

| 終了コード | 意味                                       |
| ---------- | ------------------------------------------ |
| 0          | 成功                                       |
| 1          | 失敗                                       |
| 2          | ツールがないなどの理由で、検査できなかった |

GitHub Actions では、次のように使います。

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
<tr><td rowspan="10">Rust</td><td><a href="docs/conventions.md">コーディング規約</a></td><td><code>repo-check</code></td></tr>
<tr><td><a href="crates/tools/src/rust/rustfmt.rs">整形</a></td><td><code>cargo fmt</code></td></tr>
<tr><td><a href="crates/tools/src/rust/clippy/lints.rs">lint、本番コードの lint</a>、<a href="crates/tools/src/rust/clippy/clippy.toml">使用禁止関数</a></td><td><code>cargo clippy</code></td></tr>
<tr><td><a href="crates/tools/src/rust/clippy/casts.rs">整数の型変換</a></td><td><code>cargo clippy</code></td></tr>
<tr><td>ビルド</td><td><code>cargo build</code></td></tr>
<tr><td>ドキュメント</td><td><code>cargo doc</code></td></tr>
<tr><td>テスト</td><td><code>cargo test</code></td></tr>
<tr><td>脆弱性、<a href="crates/tools/src/rust/cargo_deny/deny.toml">ライセンス、取得元</a></td><td><code>cargo deny</code></td></tr>
<tr><td>未使用の依存</td><td><code>cargo machete</code></td></tr>
<tr><td>未使用の <code>workspace.dependencies</code></td><td><code>cargo deny</code></td></tr>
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

- `rustfmt.toml` や `pyproject.toml` の `[tool.ruff]` などのツールの設定は使わず、どのリポジトリも同じ設定で検査します。
- Python は `pyproject.toml`、TypeScript は `bun.lock` があるフォルダの中だけを検査します。
- 過去のコミットの秘密情報、JavaScript、ルートのワークスペースに入っていない Rust のビルドとテストは、検査しません。

## 開発

repo-check を直してコミットしたときに、手元の `repo-check` コマンドも自動で入れ直すには、`.git/hooks/post-commit` に次の内容を置きます。フックはコミットされないので、PC ごとに置いてください。

```sh
#!/bin/sh
# rebase 中は、作り直すコミットの数だけビルドが走るので飛ばす
if [ -d "$(git rev-parse --git-path rebase-merge)" ] || [ -d "$(git rev-parse --git-path rebase-apply)" ]; then
    exit 0
fi

if ! cargo install --locked --path crates/repo-check; then
    echo "repo-check を入れ直せませんでした。コミットは残り、コマンドは前の版のままです" >&2
    exit 1
fi
```

rebase と `git pull` のあとは、`git hook run post-commit` で入れ直してください。

## ライセンス

[GPL-3.0-or-later](LICENSE)
