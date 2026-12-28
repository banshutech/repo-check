use crate::Error;
use crate::definition::check::{Check, Outcome, SuccessCondition};
use std::env;
use std::path::Path;
use std::process::Command;

const CONFUSES_CARGO_MACHETE: &str = "CARGO_PKG_NAME";

const IGNORED_VARIABLES: &[&str] = &["GITLEAKS_CONFIG", "GITLEAKS_CONFIG_TOML", "SHELLCHECK_OPTS"];

pub fn run(check: &Check, root: &Path) -> Result<Outcome, Error> {
    let start_error = |source| Error::Start {
        program: check.program.clone(),
        source,
    };
    let mut command = build_command(check, root);
    command.args(&check.arguments).args(&check.lint_arguments);
    match check.success_condition {
        SuccessCondition::ExitCode => {
            let status = command.status().map_err(start_error)?;
            Ok(if status.success() {
                Outcome::Succeeded
            } else {
                Outcome::Failed
            })
        }
        SuccessCondition::Judge(judge) => {
            let output = command.output().map_err(start_error)?;
            Ok(judge(&output, &root.join(check.dir.as_path())))
        }
    }
}

fn build_command(check: &Check, root: &Path) -> Command {
    let mut command = Command::new(&check.program);
    command.current_dir(root.join(check.dir.as_path()));
    for (name, _) in env::vars_os() {
        if is_ignored(&name.to_string_lossy()) {
            command.env_remove(name);
        }
    }
    for variable in &check.variables {
        command.env(variable.name, &variable.value);
    }
    command
}

fn is_ignored(variable: &str) -> bool {
    variable == CONFUSES_CARGO_MACHETE
        || IGNORED_VARIABLES.contains(&variable)
        || variable.ends_with("RUSTFLAGS")
        || variable.ends_with("RUSTDOCFLAGS")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::dir_in_repository::DirInRepository;

    fn check(command: &str) -> Check {
        Check::new("test", &DirInRepository::new(Path::new("src")), command)
    }

    fn run_here(check: &Check) -> Result<Outcome, Error> {
        run(check, Path::new(env!("CARGO_MANIFEST_DIR")))
    }

    #[test]
    fn success_is_decided_by_the_exit_code() {
        let run = |command: &str| run_here(&check(command));
        assert!(matches!(run("cargo --version"), Ok(Outcome::Succeeded)));
        assert!(matches!(run("cargo no-such-command"), Ok(Outcome::Failed)));
        let error = run("no-such-program").expect_err("the program does not exist");
        assert!(error.to_string().contains("`no-such-program`"), "{error}");
    }

    #[test]
    fn variables_that_change_the_result_are_ignored() {
        assert!(is_ignored("SHELLCHECK_OPTS") && is_ignored("RUSTFLAGS"));
        assert!(is_ignored("CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS"));
        assert!(is_ignored("CARGO_ENCODED_RUSTDOCFLAGS"));
        assert!(!is_ignored("PATH") && !is_ignored("CARGO_TARGET_DIR"));
    }
}
