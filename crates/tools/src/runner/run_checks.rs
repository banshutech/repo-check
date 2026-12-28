use super::{check_list, generated_file_list, process, scratch_files};
use crate::Error;
use crate::definition::check::{Check, Outcome};
use repository::Repository;
use std::path::Path;

pub fn run_checks(root: &Path, repository: &Repository) -> Result<Vec<String>, Error> {
    let generated = generated_file_list::list_generated_files();
    scratch_files::prepare(root, &generated, &repository.paths)?;
    let checks = check_list::list_checks(repository);
    run_in_order(&checks, &|check| {
        eprintln!("\n[{}] {}", check.title(), check.shown_command());
        process::run(check, root)
    })
}

fn run_in_order(
    checks: &[Check],
    run: &dyn Fn(&Check) -> Result<Outcome, Error>,
) -> Result<Vec<String>, Error> {
    let mut failures = Vec::new();
    for check in checks {
        if run(check)? == Outcome::Failed {
            failures.push(check.title());
        }
    }
    Ok(failures)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::dir_in_repository::DirInRepository;

    #[test]
    fn every_check_runs_even_after_a_failure() {
        let check = |name, dir: &str| Check::new(name, &DirInRepository::new(Path::new(dir)), "");
        let checks = [check("整形", ""), check("整形", "b"), check("秘密情報", "")];
        let failures_when = |failing: &str| {
            let run = |check: &Check| {
                Ok(if check.name == failing {
                    Outcome::Failed
                } else {
                    Outcome::Succeeded
                })
            };
            run_in_order(&checks, &run).expect("every check starts")
        };
        assert_eq!(failures_when(""), [""; 0]);
        assert_eq!(failures_when("整形"), ["整形", "整形（b）"]);
    }
}
