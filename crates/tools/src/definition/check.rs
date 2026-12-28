use super::dir_in_repository::DirInRepository;
use super::environment_variable::EnvironmentVariable;

#[derive(Debug, Clone)]
pub struct Check {
    pub name: &'static str,
    pub dir: DirInRepository,
    pub program: String,
    pub arguments: Vec<String>,
    pub build_role: BuildRole,
    pub variables: Vec<EnvironmentVariable>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildRole {
    IsBuild,
    NeedsBuild,
    Independent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Succeeded,
    Failed,
}

impl Check {
    pub fn new(name: &'static str, dir: &DirInRepository, command: &str) -> Self {
        let (program, arguments) = command.split_once(' ').unwrap_or((command, ""));
        Self {
            name,
            dir: dir.clone(),
            program: program.to_owned(),
            arguments: split_arguments(arguments),
            build_role: BuildRole::Independent,
            variables: Vec::new(),
        }
    }

    pub fn with_variable(mut self, name: &'static str, value: String) -> Self {
        self.variables.push(EnvironmentVariable { name, value });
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
        format!("{} {}", self.program, self.arguments.join(" "))
    }
}

fn split_arguments(arguments: &str) -> Vec<String> {
    let arguments = arguments.split(' ').filter(|argument| !argument.is_empty());
    arguments.map(str::to_owned).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn a_title_names_a_directory_below_the_root() {
        let title =
            |dir: &str| Check::new("lint", &DirInRepository::new(Path::new(dir)), "").title();
        assert_eq!(title(""), "lint");
        assert_eq!(title("b"), "lint（b）");
    }
}
