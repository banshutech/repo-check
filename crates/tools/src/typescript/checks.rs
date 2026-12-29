use super::typescript_project::TypeScriptProject;
use super::{oxlint, tsc};
use crate::definition::check::Check;
use crate::definition::generated_file::GeneratedFile;
use repository::Repository;

pub fn list_checks(repository: &Repository) -> Vec<Check> {
    let mut checks = Vec::new();
    for project in TypeScriptProject::find_all(repository) {
        checks.extend(oxlint::check(&project));
        checks.extend(tsc::list_checks(&project));
    }
    checks
}

pub fn list_generated_files() -> Vec<GeneratedFile> {
    vec![oxlint::settings()]
}
