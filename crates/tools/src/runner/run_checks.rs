use super::{check_list, process, scratch_files};
use crate::Error;
use crate::definition::check::{Check, Outcome};
use repository::Repository;
use std::path::Path;

pub fn run_checks(root: &Path, repository: &Repository) -> Result<Vec<String>, Error> {
    scratch_files::prepare(root, &repository.paths)?;
    let checks = check_list::list_checks();
    run_in_order(&checks, &|check| {
        eprintln!("\n[{}] {}", check.name, check.shown_command());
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
            failures.push(check.name.to_owned());
        }
    }
    Ok(failures)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_check_runs_even_after_a_failure() {
        let check = |name| Check::new(name, "");
        let checks = [check("秘密情報"), check("別の検査")];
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
        assert_eq!(failures_when("秘密情報"), ["秘密情報"]);
    }
}
