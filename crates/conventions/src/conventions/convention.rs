use crate::syntax::ParsedFile;
use crate::violation::Violation;

pub struct Convention {
    pub id: &'static str,
    pub file_check: Option<FileCheck>,
}

type FileCheck = fn(&ParsedFile<'_>) -> Vec<Violation>;

impl Convention {
    pub const fn new(id: &'static str) -> Self {
        Self {
            id,
            file_check: None,
        }
    }

    pub const fn for_files(self, check: FileCheck) -> Self {
        Self {
            file_check: Some(check),
            ..self
        }
    }
}
