use super::rustfmt;
use crate::definition::check::Check;
use crate::definition::dir_in_repository::DirInRepository;
use crate::definition::generated_file::GeneratedFile;
use repository::Repository;

pub fn list_checks(repository: &Repository) -> Vec<Check> {
    let workspaces = repository.workspaces().into_iter();
    workspaces
        .map(|workspace| rustfmt::check(&DirInRepository::of_workspace(&workspace)))
        .collect()
}

pub fn list_generated_files() -> Vec<GeneratedFile> {
    vec![rustfmt::no_settings()]
}
