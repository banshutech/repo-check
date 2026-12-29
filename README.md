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

## 検査内容

| 検査対象       | 検査内容                                                                                                                   | ツール                     |
| -------------- | -------------------------------------------------------------------------------------------------------------------------- | -------------------------- |
| 共通           | 秘密情報                                                                                                                   | `gitleaks`                 |
| Rust           | [コーディング規約](docs/conventions.md)                                                                                    | `repo-check`               |
| Rust           | [整形](crates/tools/src/rust/rustfmt.rs)                                                                                   | `cargo fmt`                |
| Rust           | [lint、本番コードの lint](crates/tools/src/rust/clippy/lints.rs)、[使用禁止関数](crates/tools/src/rust/clippy/clippy.toml) | `cargo clippy`             |
| Rust           | [整数の型変換](crates/tools/src/rust/clippy/casts.rs)                                                                      | `cargo clippy`             |
| Rust           | ビルド                                                                                                                     | `cargo build`              |
| Rust           | ドキュメント                                                                                                               | `cargo doc`                |
| Rust           | テスト                                                                                                                     | `cargo test`               |
| Rust           | 脆弱性、[ライセンス、取得元](crates/tools/src/rust/cargo_deny/deny.toml)                                                   | `cargo deny`               |
| Rust           | 未使用の依存                                                                                                               | `cargo machete`            |
| Rust           | 未使用の `workspace.dependencies`                                                                                          | `cargo deny`               |
| GitHub Actions | ワークフロー                                                                                                               | `actionlint`、`shellcheck` |
| GitHub Actions | [無効化コメント](crates/tools/src/disabling_comments.rs)                                                                   | `repo-check`               |
| Python         | [コーディング規約](docs/python-conventions.md)                                                                             | `repo-check`               |
| Python         | 整形、[lint](crates/tools/src/python/ruff.toml)                                                                            | `ruff`                     |
| Python         | [型](crates/tools/src/python/basedpyright.json)                                                                            | `basedpyright`             |
| Python         | テスト                                                                                                                     | `pytest`                   |
| TypeScript     | [コーディング規約](docs/typescript-conventions.md)                                                                         | `repo-check`、`oxlint`     |
| TypeScript     | [整形](crates/tools/src/typescript/oxfmt.json)                                                                             | `oxfmt`                    |
| TypeScript     | 型                                                                                                                         | `tsc`                      |
| TypeScript     | [lint](crates/tools/src/typescript/oxlint.json)                                                                            | `oxlint`                   |
| TypeScript     | テスト                                                                                                                     | `bun run test`             |
| TypeScript     | [無効化コメント](crates/tools/src/disabling_comments.rs)                                                                   | `repo-check`               |

- ツールの設定（`rustfmt.toml`、`clippy.toml`、`pyproject.toml` の `[tool.ruff]` など）は使わず、どのリポジトリも同じ設定で検査します。`RUSTFLAGS` や `PYTEST_ADDOPTS` のように、検査の結果を変える[環境変数](crates/tools/src/runner/process.rs)も無視します。
- 秘密情報は、現在のファイルだけを検査します。過去のコミットは検査しません。zip などの圧縮ファイルは、中も1段だけ検査します。
- Rust のコードがあるときは、ルートに `Cargo.toml` が必要です。ビルド、ドキュメント、テストは、ルートのワークスペースだけを検査します。`exclude` に書いたワークスペースは、マイコン用など、PC で実行できないことがあるためです。
- 整数の型変換は、定数と `const fn` の中を検査しません。そこでは `try_from` を呼び出せないためです。
- 脆弱性の検査では、保守が終わった直接の依存と、取り下げられたバージョンも失敗にします。
- 依存のライセンスは、自分のコードの公開を求めず、GPL-3.0 と両立するものだけを使えます。
- パッケージ名とライブラリ名が違う依存は、`Cargo.toml` の `[package.metadata.cargo-machete]` に `renamed = { rustls-webpki = "webpki" }` のように書くと、未使用と間違われません。
- ワークフローの `runs-on` の名前は検査しません。セルフホストランナーの名前と打ち間違いを区別できないためです。
- Python は、`pyproject.toml` があるフォルダの中だけを検査します。ノートブックは、整形と lint だけを検査します。Python 3.10 以降が必要です。
- TypeScript は、`bun.lock` があるフォルダの中だけを検査します。型は `tsconfig.json` ごとに検査するので、別の名前の設定にしか含まれないファイルの型は検査しません。JavaScript は検査しません。整形では改行を LF にそろえるので、Windows では `.gitattributes` に `* text=auto eol=lf` と書いてください。
- TypeScript のテストは、`package.json` の `scripts` に書いた `test` を実行します。`*.test.ts` か `*.spec.ts` があるのに `test` がないときは、失敗にします。
- TypeScript の依存は、先に `bun install` でインストールしておいてください。GitHub Actions では、`repo-check` の前に `bun install --frozen-lockfile` を実行してください。

## ライセンス

[GPL-3.0-or-later](LICENSE)
