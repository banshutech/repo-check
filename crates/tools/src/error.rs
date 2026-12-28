use std::io;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("`{program}` を起動できません。インストールされているか確認してください")]
    Start { program: String, source: io::Error },
    #[error("次のツールを使用できません。インストールと設定を確認してください\n- {tools}")]
    MissingTools { tools: String },
    #[error("結果を出力できません")]
    Print { source: io::Error },
    #[error("`{path}` を読み込めません")]
    Read { path: PathBuf, source: io::Error },
    #[error("`{path}` に書き込めません")]
    Write { path: PathBuf, source: io::Error },
    #[error("`{path}` を削除できません")]
    Remove { path: PathBuf, source: io::Error },
    #[error("`{path}` をコピーできません")]
    Copy { path: PathBuf, source: io::Error },
}
