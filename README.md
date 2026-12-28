# repo-check

リポジトリの検査ツール

## インストール方法

```pwsh
cargo install --locked --git https://github.com/banshutech/repo-check repo-check
cargo install --locked cargo-machete@0.10.1
winget install Gitleaks.Gitleaks
```

`Cargo.lock` は、コミットしておいてください。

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

## 検査内容

| 検査対象 | 検査内容                                 | ツール          |
| -------- | ---------------------------------------- | --------------- |
| 共通     | 秘密情報                                 | `gitleaks`      |
| Rust     | [コーディング規約](docs/conventions.md)  | `repo-check`    |
| Rust     | [整形](crates/tools/src/rust/rustfmt.rs) | `cargo fmt`     |
| Rust     | ビルド                                   | `cargo build`   |
| Rust     | ドキュメント                             | `cargo doc`     |
| Rust     | テスト                                   | `cargo test`    |
| Rust     | 未使用の依存                             | `cargo machete` |

- ツールの設定（`rustfmt.toml` など）は使わず、どのリポジトリも同じ設定で検査します。`RUSTFLAGS` のように、検査の結果を変える[環境変数](crates/tools/src/runner/process.rs)も無視します。
- 秘密情報は、現在のファイルだけを検査します。過去のコミットは検査しません。zip などの圧縮ファイルは、中も1段だけ検査します。
- Rust のコードがあるときは、ルートに `Cargo.toml` が必要です。ビルド、ドキュメント、テストは、ルートのワークスペースだけを検査します。`exclude` に書いたワークスペースは、マイコン用など、PC で実行できないことがあるためです。
- パッケージ名とライブラリ名が違う依存は、`Cargo.toml` の `[package.metadata.cargo-machete]` に `renamed = { rustls-webpki = "webpki" }` のように書くと、未使用と間違われません。

## ライセンス

[GPL-3.0-or-later](LICENSE)
