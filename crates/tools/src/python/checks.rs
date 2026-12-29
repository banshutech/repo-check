use super::python_project::PythonProject;
use super::{basedpyright, conventions, pytest, ruff};
use crate::definition::check::Check;
use crate::definition::generated_file::GeneratedFile;
use repository::Repository;

pub fn list_checks(repository: &Repository) -> Vec<Check> {
    let mut checks = Vec::new();
    for project in PythonProject::find_all(repository) {
        checks.extend(conventions::check(&project));
        checks.extend(ruff::list_checks(&project));
        checks.extend(basedpyright::check(&project));
        checks.extend(pytest::check(&project));
    }
    checks
}

pub fn list_generated_files(repository: &Repository) -> Vec<GeneratedFile> {
    let mut files = vec![
        basedpyright::shared_settings(),
        conventions::script(),
        ruff::shared_settings(),
    ];
    for project in PythonProject::find_all(repository) {
        files.push(ruff::project_settings(&project));
        files.push(ruff::file_list(&project));
        files.push(basedpyright::project_settings(&project));
    }
    files
}
