use anyhow::bail;
use std::env;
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
    Ok(())
}
