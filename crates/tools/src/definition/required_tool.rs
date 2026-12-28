#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequiredTool {
    pub name: String,
    pub version_command: String,
}

impl RequiredTool {
    pub fn new(name: &str, version_command: &str) -> Self {
        Self {
            name: name.to_owned(),
            version_command: version_command.to_owned(),
        }
    }
}
