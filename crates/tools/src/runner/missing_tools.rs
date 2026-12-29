use super::{check_list, process};
use crate::Error;
use crate::definition::check::Check;
use crate::definition::required_tool::RequiredTool;
use repository::Repository;
use std::collections::BTreeSet;
use std::path::Path;

pub fn require_tools(root: &Path, repository: &Repository) -> Result<(), Error> {
    let missing = find_missing_tools(&check_list::list_checks(repository), root);
    if missing.is_empty() {
        Ok(())
    } else {
        let tools = missing.join("\n- ");
        Err(Error::MissingTools { tools })
    }
}

fn find_missing_tools(checks: &[Check], root: &Path) -> Vec<String> {
    let mut known = BTreeSet::new();
    let mut missing = Vec::new();
    for check in checks {
        for tool in &check.required_tools {
            if !known.insert(tool.name.as_str()) {
                continue;
            }
            if let Some(description) = find_missing_tool(tool, check, root)
                && !missing.contains(&description)
            {
                missing.push(description);
            }
        }
    }
    missing
}

fn find_missing_tool(tool: &RequiredTool, check: &Check, root: &Path) -> Option<String> {
    let mut words = tool.version_command.split(' ');
    let program = words.next().unwrap_or_default();
    let Ok(mut command) = process::build_command(program, check, root) else {
        return Some(program.to_owned());
    };
    command
        .args(words)
        .env("CARGO_TERM_COLOR", "never")
        .env("NO_COLOR", "1");
    let Ok(output) = command.output() else {
        return Some(program.to_owned());
    };
    if output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stderr);
    let reason = text.lines().find(|line| line.starts_with("error"));
    let description = reason.map(|reason| format!("{}: {reason}", tool.name));
    Some(description.unwrap_or_else(|| tool.name.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::dir_in_repository::DirInRepository;

    fn check(command: &str) -> Check {
        Check::new("test", &DirInRepository::root(), command)
    }

    fn describe(tool: &RequiredTool) -> Option<String> {
        let colorful = check("cargo").with_variable("CARGO_TERM_COLOR", "always".to_owned());
        find_missing_tool(tool, &colorful, Path::new("."))
    }

    #[test]
    fn a_program_or_a_subcommand_may_be_missing() {
        let describe = |name: &str, command: &str| describe(&RequiredTool::new(name, command));
        assert_eq!(describe("cargo", "cargo --version"), None);
        let subcommand = describe("cargo-no-such", "cargo no-such-command --version");
        let expected = "cargo-no-such: error: no such command: `no-such-command`";
        assert_eq!(subcommand.as_deref(), Some(expected));
        let program = describe("a", "no-such-program run a --version");
        assert_eq!(program.as_deref(), Some("no-such-program"));
    }

    #[test]
    fn every_missing_tool_is_listed_once() {
        let missing_from = |tools: [RequiredTool; 2]| {
            let checks = tools.map(|tool| check("cargo").with_required_tool(tool));
            find_missing_tools(&checks, Path::new("."))
        };
        let subcommand = RequiredTool::new("cargo-no-such", "cargo no-such-command --version");
        let expected = "cargo-no-such: error: no such command: `no-such-command`";
        assert_eq!(missing_from([subcommand.clone(), subcommand]), [expected]);
        let through = |name| RequiredTool::new(name, "no-such-program run --version");
        assert_eq!(
            missing_from([through("a"), through("b")]),
            ["no-such-program"]
        );
    }
}
