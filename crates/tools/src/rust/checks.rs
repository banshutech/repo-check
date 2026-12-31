use super::{cargo, cargo_deny, cargo_machete, clippy, rustfmt};
use crate::definition::check::Check;
use crate::definition::dir_in_repository::DirInRepository;
use crate::definition::generated_file::GeneratedFile;
use repository::{Repository, file_names};

pub fn list_format_checks(repository: &Repository) -> Vec<Check> {
    let workspaces = repository.workspaces().into_iter();
    workspaces
        .map(|workspace| rustfmt::check(&DirInRepository::of_workspace(&workspace)))
        .collect()
}

pub fn list_checks(repository: &Repository) -> Vec<Check> {
    let mut paths = repository.paths.iter();
    if !paths.any(|path| file_names::is_rust(path) || file_names::is_manifest(path)) {
        return Vec::new();
    }
    let mut checks = vec![cargo_machete::check()];
    for workspace in &repository.workspaces() {
        let dir = DirInRepository::of_workspace(workspace);
        checks.extend(cargo_deny::check::list_checks(&dir));
    }
    checks.push(cargo::build_root_workspace());
    checks.extend(clippy::checks::list_checks(repository));
    checks.push(cargo::document_root_workspace());
    checks.push(cargo::test_root_workspace());
    if has_extra_checks(repository) {
        checks.push(cargo::run_extra_checks());
    }
    checks
}

fn has_extra_checks(repository: &Repository) -> bool {
    let workspaces = repository.workspaces();
    let mut roots = workspaces.iter();
    let Some(root) = roots.find(|workspace| DirInRepository::of_workspace(workspace).is_root())
    else {
        return false;
    };
    let mut names = root.packages.iter().map(|package| package.package_name());
    names.any(|name| name == Some(cargo::EXTRA_CHECK_PACKAGE))
}

pub fn list_generated_files(repository: &Repository) -> Vec<GeneratedFile> {
    vec![
        rustfmt::no_settings(),
        clippy::checks::settings(),
        cargo_deny::check::settings(repository),
    ]
}
