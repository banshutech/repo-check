use super::typescript_project::TypeScriptProject;
use super::{conventions, ignore_file, oxfmt, oxlint, test_script, tsc};
use crate::definition::check::Check;
use crate::definition::generated_file::GeneratedFile;
use repository::Repository;

pub fn list_checks(repository: &Repository) -> Vec<Check> {
    let mut checks = Vec::new();
    for project in TypeScriptProject::find_all(repository) {
        checks.extend(conventions::check(&project));
        checks.extend(oxfmt::check(&project));
        checks.extend(oxlint::check(&project));
        checks.extend(tsc::list_checks(&project));
        checks.extend(test_script::check(&project));
    }
    checks
}

pub fn list_generated_files() -> Vec<GeneratedFile> {
    let mut files = conventions::list_generated_files();
    files.extend([
        ignore_file::no_ignored_files(),
        oxfmt::settings(),
        oxlint::settings(),
    ]);
    files
}
