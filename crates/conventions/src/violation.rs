use repository::LineNumber;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    pub path: PathBuf,
    pub line: LineNumber,
    pub column: usize,
    pub message: String,
}

impl Violation {
    pub fn on_line(path: impl Into<PathBuf>, line: LineNumber, message: &str) -> Self {
        Self {
            path: path.into(),
            line,
            column: 1,
            message: message.to_owned(),
        }
    }
}
