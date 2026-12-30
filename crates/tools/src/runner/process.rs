use crate::Error;
use crate::definition::check::{Check, Outcome, SuccessCondition};
use crate::definition::scratch_dir;
use std::env;
use std::io;
use std::path::{self, Path};
use std::process::Command;

const CLIPPY_SETTINGS_DIR: &str = "CLIPPY_CONF_DIR";

const CONFUSES_CARGO_MACHETE: &str = "CARGO_PKG_NAME";

const IGNORED_VARIABLES: &[&str] = &[
    "GITLEAKS_CONFIG",
    "GITLEAKS_CONFIG_TOML",
    "PYTEST_ADDOPTS",
    "SHELLCHECK_OPTS",
];

pub fn run(check: &Check, root: &Path) -> Result<Outcome, Error> {
    let start_error = |source| Error::Start {
        program: check.program.clone(),
        source,
    };
    let mut command = build_command(&check.program, check, root).map_err(start_error)?;
    command
        .args(&check.arguments)
        .args(&check.omitted_arguments);
    match check.success_condition {
        SuccessCondition::ExitCodes(successes) => {
            let status = command.status().map_err(start_error)?;
            let is_success = status.code().is_some_and(|code| successes.contains(&code));
            Ok(if is_success {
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

pub fn build_command(program: &str, check: &Check, root: &Path) -> io::Result<Command> {
    let mut command = Command::new(program);
    command.current_dir(root.join(check.dir.as_path()));
    for (name, _) in env::vars_os() {
        if is_ignored(&name.to_string_lossy()) {
            command.env_remove(name);
        }
    }
    let settings_dir = path::absolute(root.join(scratch_dir::PATH))?;
    command.env(CLIPPY_SETTINGS_DIR, settings_dir);
    for variable in &check.variables {
        command.env(variable.name, &variable.value);
    }
    Ok(command)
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
        assert!(is_ignored("PYTEST_ADDOPTS") && is_ignored("RUSTFLAGS"));
        assert!(is_ignored("CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS"));
        assert!(is_ignored("CARGO_ENCODED_RUSTDOCFLAGS"));
        assert!(!is_ignored("PATH") && !is_ignored("CARGO_TARGET_DIR"));
    }

    #[test]
    fn clippy_finds_its_settings_from_any_directory() {
        let command = build_command("cargo", &check("cargo"), Path::new("."));
        let command = command.expect("the current directory exists");
        let expected = env::current_dir().expect("the current directory exists");
        let expected = expected.join("target").join("repo-check");
        let dir = command
            .get_envs()
            .find(|(name, _)| *name == CLIPPY_SETTINGS_DIR);
        let dir = dir.and_then(|(_, value)| value).map(Path::new);
        assert_eq!(dir, Some(expected.as_path()));
    }

    #[test]
    fn other_exit_codes_may_be_a_success() {
        let check = check("git -c").with_argument("alias.none=!exit 5".to_owned());
        let mut check = check.with_argument("none".to_owned());
        assert!(matches!(run_here(&check), Ok(Outcome::Failed)));
        check.success_condition = SuccessCondition::ExitCodes(&[0, 5]);
        assert!(matches!(run_here(&check), Ok(Outcome::Succeeded)));
    }
}
