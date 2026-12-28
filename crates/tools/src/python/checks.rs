use super::python_project::PythonProject;
use super::ruff;
use crate::definition::check::Check;
use crate::definition::generated_file::GeneratedFile;
use repository::Repository;

pub fn list_checks(repository: &Repository) -> Vec<Check> {
    let mut checks = Vec::new();
    for project in PythonProject::find_all(repository) {
        checks.extend(ruff::list_checks(&project));
    }
    checks
}

pub fn list_generated_files(repository: &Repository) -> Vec<GeneratedFile> {
    let mut files = Vec::new();
    for project in PythonProject::find_all(repository) {
        files.push(ruff::settings(&project));
        files.push(ruff::file_list(&project));
    }
    files
}
