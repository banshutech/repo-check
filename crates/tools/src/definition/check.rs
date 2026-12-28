use super::dir_in_repository::DirInRepository;
use super::environment_variable::EnvironmentVariable;
use super::required_tool::RequiredTool;
use std::path::Path;
use std::process::Output;

#[derive(Debug, Clone)]
pub struct Check {
    pub name: &'static str,
    pub dir: DirInRepository,
    pub program: String,
    pub arguments: Vec<String>,
    pub lint_arguments: Vec<String>,
    pub build_role: BuildRole,
    pub success_condition: SuccessCondition,
    pub variables: Vec<EnvironmentVariable>,
    pub required_tools: Vec<RequiredTool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildRole {
    IsBuild,
    NeedsBuild,
    Independent,
}

#[derive(Debug, Clone, Copy)]
pub enum SuccessCondition {
    ExitCodes(&'static [i32]),
    Judge(fn(&Output, &Path) -> Outcome),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Succeeded,
    Failed,
}

impl Check {
    pub fn new(name: &'static str, dir: &DirInRepository, command: &str) -> Self {
        let (program, arguments) = command.split_once(' ').unwrap_or((command, ""));
        let version_command = format!("{program} --version");
        Self {
            name,
            dir: dir.clone(),
            program: program.to_owned(),
            arguments: split_arguments(arguments),
            lint_arguments: Vec::new(),
            build_role: BuildRole::Independent,
            success_condition: SuccessCondition::ExitCodes(&[0]),
            variables: Vec::new(),
            required_tools: vec![RequiredTool::new(program, &version_command)],
        }
    }

    pub fn with_argument(mut self, argument: String) -> Self {
        self.arguments.push(argument);
        self
    }

    pub fn with_lint_arguments(mut self, arguments: &str) -> Self {
        self.lint_arguments.extend(split_arguments(arguments));
        self
    }

    pub fn with_variable(mut self, name: &'static str, value: String) -> Self {
        self.variables.push(EnvironmentVariable { name, value });
        self
    }

    pub fn with_required_tool(mut self, tool: RequiredTool) -> Self {
        self.required_tools.push(tool);
        self
    }

    pub fn needing_build(self) -> Self {
        Self {
            build_role: BuildRole::NeedsBuild,
            ..self
        }
    }

    pub fn title(&self) -> String {
        if self.dir.is_root() {
            self.name.to_owned()
        } else {
            format!("{}（{}）", self.name, self.dir.as_path().display())
        }
    }

    pub fn shown_command(&self) -> String {
        let mut words = vec![self.program.clone()];
        words.extend(self.arguments.iter().map(|argument| quote(argument)));
        if !self.lint_arguments.is_empty() {
            words.push("（lint の指定は省略）".to_owned());
        }
        words.join(" ")
    }
}

fn quote(argument: &str) -> String {
    if argument.contains(' ') {
        format!("\"{argument}\"")
    } else {
        argument.to_owned()
    }
}

fn split_arguments(arguments: &str) -> Vec<String> {
    let arguments = arguments.split(' ').filter(|argument| !argument.is_empty());
    arguments.map(str::to_owned).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shown_command_says_that_lints_are_left_out() {
        let check = Check::new("test", &DirInRepository::root(), "cargo clippy --locked");
        let check = check.with_lint_arguments("-- --deny  warnings");
        assert_eq!(check.lint_arguments, ["--", "--deny", "warnings"]);
        let expected = "cargo clippy --locked （lint の指定は省略）";
        assert_eq!(check.shown_command(), expected);
        let check = Check::new("test", &DirInRepository::root(), "actionlint -ignore");
        let check = check.with_argument("a b".to_owned());
        assert_eq!(check.shown_command(), "actionlint -ignore \"a b\"");
    }

    #[test]
    fn a_title_names_a_directory_below_the_root() {
        let title =
            |dir: &str| Check::new("lint", &DirInRepository::new(Path::new(dir)), "").title();
        assert_eq!(title(""), "lint");
        assert_eq!(title("b"), "lint（b）");
    }
}
