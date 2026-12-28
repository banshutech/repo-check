use crate::syntax::ParsedFile;
use crate::violation::Violation;
use repository::Repository;

pub struct Convention {
    pub id: &'static str,
    pub file_check: Option<FileCheck>,
    pub repository_check: Option<RepositoryCheck>,
}

type FileCheck = fn(&ParsedFile<'_>) -> Vec<Violation>;

type RepositoryCheck = fn(&Repository) -> Vec<Violation>;

impl Convention {
    pub const fn new(id: &'static str) -> Self {
        Self {
            id,
            file_check: None,
            repository_check: None,
        }
    }

    pub const fn for_files(self, check: FileCheck) -> Self {
        Self {
            file_check: Some(check),
            ..self
        }
    }

    pub const fn for_repository(self, check: RepositoryCheck) -> Self {
        Self {
            repository_check: Some(check),
            ..self
        }
    }
}
