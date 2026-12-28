use std::io;
use std::path::PathBuf;
use std::string::FromUtf8Error;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("`git` を起動できません。インストールされているか確認してください")]
    GitStart { source: io::Error },
    #[error("git のリポジトリのルートで実行してください（{message}）")]
    NoRepository { message: String },
    #[error("`git {subcommand}` が失敗しました: {message}")]
    GitFailure { subcommand: String, message: String },
    #[error("`git {subcommand}` の出力が UTF-8 ではありません")]
    NonUtf8Output {
        subcommand: String,
        source: FromUtf8Error,
    },
    #[error("`{path}` を読み込めません")]
    Read { path: PathBuf, source: io::Error },
}
