use crate::summary;
use anyhow::bail;
use conventions::Report;
use repository::{Repository, git};
use std::env;
use std::io;
use std::path::Path;
use std::process::ExitCode;

const FAILED: u8 = 1;
const COULD_NOT_CHECK: u8 = 2;

pub fn run() -> ExitCode {
    match run_all_checks() {
        Ok(failures) if failures.is_empty() => {
            eprintln!("\nすべて成功しました。");
            ExitCode::SUCCESS
        }
        Ok(failures) => {
            eprintln!("\n次の項目が失敗しました。\n- {}", failures.join("\n- "));
            ExitCode::from(FAILED)
        }
        Err(error) => {
            eprintln!("エラー: {error:#}");
            ExitCode::from(COULD_NOT_CHECK)
        }
    }
}

fn run_all_checks() -> anyhow::Result<Vec<String>> {
    if env::args_os().len() > 1 {
        bail!("引数は指定できません。`repo-check` とだけ入力してください");
    }
    let root = Path::new(".");
    require_root(root)?;
    let repository = Repository::read(root)?;
    tools::require_tools(root, &repository)?;
    let mut failures = check_conventions(&repository)?;
    failures.extend(tools::run_checks(root, &repository)?);
    Ok(failures)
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

fn check_conventions(repository: &Repository) -> anyhow::Result<Vec<String>> {
    use std::io::Write;

    let report = Report::new(repository);
    let mut output = io::stdout().lock();
    for entry in &report.entries {
        writeln!(output, "{entry}")?;
    }
    eprintln!("{}", summary::describe(&report, repository));
    if report.entries.is_empty() {
        Ok(Vec::new())
    } else {
        let count = report.entries.len();
        Ok(vec![format!("コーディング規約: {count} 件")])
    }
}
