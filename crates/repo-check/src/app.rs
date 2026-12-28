use anyhow::bail;
use repository::git;
use std::env;
use std::path::Path;
use std::process::ExitCode;

const COULD_NOT_CHECK: u8 = 2;

pub fn run() -> ExitCode {
    match run_all_checks() {
        Ok(()) => {
            eprintln!("すべて成功しました。");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("エラー: {error:#}");
            ExitCode::from(COULD_NOT_CHECK)
        }
    }
}

fn run_all_checks() -> anyhow::Result<()> {
    if env::args_os().len() > 1 {
        bail!("引数は指定できません。`repo-check` とだけ入力してください");
    }
    require_root(Path::new("."))
}

fn require_root(dir: &Path) -> anyhow::Result<()> {
    let path = git::path_from_root(dir)?;
    if path.as_os_str().is_empty() {
        return Ok(());
    }
    bail!(
        "リポジトリのルートで実行してください（ここは `{}` です）",
        path.display()
    )
}
