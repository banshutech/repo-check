# repo-check

リポジトリの検査ツール

## インストール方法

```pwsh
cargo install --locked --git https://github.com/banshutech/repo-check repo-check
```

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

## ライセンス

[GPL-3.0-or-later](LICENSE)
