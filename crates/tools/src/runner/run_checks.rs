use super::{check_list, generated_file_list, process, progress, scratch_files};
use crate::definition::check::{BuildRole, Check, Outcome};
use crate::{Error, disabling_comments};
use repository::Repository;
use std::io;
use std::path::Path;
use std::time::Instant;

pub fn run_checks(root: &Path, repository: &Repository) -> Result<Vec<String>, Error> {
    let generated = generated_file_list::list_generated_files(repository);
    scratch_files::prepare(root, &generated, &repository.paths)?;
    let mut failures = check_disabling_comments(root, repository)?;
    let checks = check_list::list_checks(repository);
    let is_colored = progress::can_show_color();
    failures.extend(run_in_order(&checks, &|check| {
        eprintln!("\n{}", progress::describe_start(check, is_colored));
        let start = Instant::now();
        let outcome = process::run(check, root)?;
        eprintln!("{}", progress::describe_end(outcome, start.elapsed()));
        Ok(outcome)
    })?);
    Ok(failures)
}

fn check_disabling_comments(root: &Path, repository: &Repository) -> Result<Vec<String>, Error> {
    use std::io::Write;

    let comments = disabling_comments::find(root, repository)?;
    let mut output = io::stdout().lock();
    for comment in &comments {
        writeln!(output, "{comment}").map_err(|source| Error::Print { source })?;
    }
    if comments.is_empty() {
        Ok(Vec::new())
    } else {
        Ok(vec!["無効化コメント".to_owned()])
    }
}

fn run_in_order(
    checks: &[Check],
    run: &dyn Fn(&Check) -> Result<Outcome, Error>,
) -> Result<Vec<String>, Error> {
    let mut is_built = true;
    let mut failures = Vec::new();
    for check in checks {
        let needs_build = check.build_role == BuildRole::NeedsBuild && check.dir.is_root();
        if !is_built && needs_build {
            failures.push(format!("{}: ビルドに失敗したため省略", check.title()));
        } else if run(check)? == Outcome::Failed {
            is_built &= check.build_role != BuildRole::IsBuild;
            failures.push(check.title());
        }
    }
    Ok(failures)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::dir_in_repository::DirInRepository;

    fn failures_when(failing: &[&str]) -> Vec<String> {
        let check = |name, dir: &str| Check::new(name, &DirInRepository::new(Path::new(dir)), "");
        let checks = [
            check("整形", ""),
            Check {
                build_role: BuildRole::IsBuild,
                ..check("ビルド", "")
            },
            check("lint", "").needing_build(),
            check("lint", "b").needing_build(),
        ];
        let run = |check: &Check| {
            Ok(if failing.contains(&check.name) {
                Outcome::Failed
            } else {
                Outcome::Succeeded
            })
        };
        run_in_order(&checks, &run).expect("every check starts")
    }

    #[test]
    fn every_check_runs_even_after_a_failure() {
        assert_eq!(failures_when(&[]), [""; 0]);
        assert_eq!(
            failures_when(&["整形", "lint"]),
            ["整形", "lint", "lint（b）"]
        );
    }

    #[test]
    fn a_failed_build_skips_what_needs_it() {
        let expected = ["ビルド", "lint: ビルドに失敗したため省略"];
        assert_eq!(failures_when(&["ビルド"]), expected);
    }
}
