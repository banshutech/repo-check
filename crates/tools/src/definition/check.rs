#[derive(Debug, Clone)]
pub struct Check {
    pub name: &'static str,
    pub program: String,
    pub arguments: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Succeeded,
    Failed,
}

impl Check {
    pub fn new(name: &'static str, command: &str) -> Self {
        let (program, arguments) = command.split_once(' ').unwrap_or((command, ""));
        Self {
            name,
            program: program.to_owned(),
            arguments: split_arguments(arguments),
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
