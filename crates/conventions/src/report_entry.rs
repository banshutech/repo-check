use crate::violation::Violation;
use std::fmt::{self, Display, Formatter};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReportEntry {
    pub(crate) violation: Violation,
    pub(crate) convention_id: &'static str,
}

impl ReportEntry {
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.violation.path
    }
}

impl Display for ReportEntry {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let Violation {
            path,
            line,
            column,
            message,
        } = &self.violation;
        let path = path.display();
        let id = self.convention_id;
        write!(formatter, "{path}:{line}:{column}: {id}: {message}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use repository::LineNumber;

    #[test]
    fn an_entry_starts_with_its_place() {
        let entry = ReportEntry {
            violation: Violation::on_line("src/lib.rs", LineNumber::new(3), "message"),
            convention_id: "syntax-error",
        };
        assert_eq!(entry.to_string(), "src/lib.rs:3:1: syntax-error: message");
    }
}
