use crate::definition::dir_in_repository::DirInRepository;
use repository::{Manifest, Repository, TargetKind, Workspace, test_names, toml_values};

const HOST_TARGET: &str = env!("HOST_TARGET");

#[derive(Debug)]
pub struct LintScope<'repository> {
    pub dir: DirInRepository,
    packages: Vec<&'repository Manifest>,
    pub target: Option<&'repository str>,
}

impl<'repository> LintScope<'repository> {
    pub fn find_all(repository: &'repository Repository) -> Vec<Self> {
        let workspaces = repository.workspaces();
        let mut scopes: Vec<Self> = workspaces.iter().map(Self::for_host).collect();
        let mut workspaces = workspaces.iter();
        if let Some(root) = workspaces.find(|workspace| is_root(workspace)) {
            let targets = other_targets(repository).into_iter();
            scopes.extend(targets.filter_map(|target| Self::for_target(repository, root, target)));
        }
        scopes
    }

    fn for_host(workspace: &Workspace<'repository>) -> Self {
        Self {
            dir: DirInRepository::of_workspace(workspace),
            packages: workspace.packages.clone(),
            target: None,
        }
    }

    fn for_target(
        repository: &Repository,
        workspace: &Workspace<'repository>,
        target: &'repository str,
    ) -> Option<Self> {
        let mut scope = Self::for_host(workspace);
        scope.target = Some(target);
        if scope.is_only_libraries() {
            let packages = &mut scope.packages;
            packages.retain(|manifest| is_no_std_library(repository, manifest));
        }
        (!scope.packages.is_empty()).then_some(scope)
    }

    pub fn production(&self) -> Vec<&'repository Manifest> {
        let packages = self.packages.iter().copied();
        packages
            .filter(|manifest| !is_for_tests(manifest))
            .collect()
    }

    pub fn select_all_code(&self) -> String {
        if self.is_only_libraries() {
            select_libraries(&self.packages)
        } else {
            "--workspace --all-targets".to_owned()
        }
    }

    pub fn select_production(&self) -> String {
        if self.is_only_libraries() {
            return select_libraries(&self.production());
        }
        let mut options = "--workspace".to_owned();
        for manifest in &self.packages {
            if let Some(name) = manifest.package_name()
                && is_for_tests(manifest)
            {
                options.push_str(&format!(" --exclude {name}"));
            }
        }
        options
    }

    fn is_only_libraries(&self) -> bool {
        self.target.is_some_and(|target| !has_std(target))
    }
}

fn is_root(workspace: &Workspace<'_>) -> bool {
    DirInRepository::of_workspace(workspace).is_root()
}

fn other_targets(repository: &Repository) -> Vec<&str> {
    let toolchain = repository.rust_toolchain.as_ref();
    let table = toolchain.and_then(|file| file.table_at("toolchain"));
    let mut targets = toml_values::strings_in(table.and_then(|table| table.get("targets")));
    targets.retain(|target| *target != HOST_TARGET);
    targets
}

fn has_std(target: &str) -> bool {
    !target.split('-').any(|part| part == "none")
}

fn is_no_std_library(repository: &Repository, manifest: &Manifest) -> bool {
    let mut targets = repository.cargo_targets(manifest).into_iter();
    let library = targets.find(|target| target.kind == TargetKind::Library);
    let file = library.and_then(|library| repository.rust_files.get(&library.root));
    let syntax = file.and_then(|file| syn::parse_file(&file.text).ok());
    syntax.is_some_and(|syntax| {
        let mut attributes = syntax.attrs.iter();
        attributes.any(|attribute| attribute.path().is_ident("no_std"))
    })
}

fn is_for_tests(manifest: &Manifest) -> bool {
    test_names::is_test_dir(&manifest.file.dir)
}

fn select_libraries(packages: &[&Manifest]) -> String {
    let names = packages
        .iter()
        .filter_map(|manifest| manifest.package_name());
    let packages: Vec<String> = names.map(|name| format!("--package {name}")).collect();
    format!("{} --lib", packages.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    fn selections(targets: &str) -> Vec<(Option<String>, String, String)> {
        let files = r#"
            # file: rust-toolchain.toml
            [toolchain]
            targets = [TARGETS]
            # file: Cargo.toml
            [workspace]
            members = ["a", "b", "testing/t"]
            exclude = ["firmware"]
            # file: a/Cargo.toml
            [package]
            name = "a"
            # file: a/src/lib.rs
            #![no_std]
            # file: a/src/main.rs
            # file: b/Cargo.toml
            [package]
            name = "b"
            # file: b/src/lib.rs
            # file: testing/t/Cargo.toml
            [package]
            name = "t"
            # file: testing/t/src/lib.rs
            #![no_std]
            # file: firmware/Cargo.toml
            [package]
            name = "firmware"
            # file: firmware/src/lib.rs
            #![no_std]
        "#;
        let repository = sample_repository::parse(&files.replace("TARGETS", targets));
        let scopes = LintScope::find_all(&repository).into_iter();
        let on_targets = scopes.filter(|scope| scope.target.is_some());
        let selections = on_targets.map(|scope| {
            let target = scope.target.map(ToOwned::to_owned);
            (target, scope.select_all_code(), scope.select_production())
        });
        selections.collect()
    }

    #[test]
    fn a_target_without_std_has_only_no_std_libraries() {
        let expected = (
            Some("thumbv7em-none-eabihf".to_owned()),
            "--package a --package t --lib".to_owned(),
            "--package a --lib".to_owned(),
        );
        assert_eq!(selections("\"thumbv7em-none-eabihf\""), [expected]);
    }

    #[test]
    fn a_target_with_std_has_the_same_code_as_the_host() {
        let expected = (
            Some("aarch64-unknown-linux-gnu".to_owned()),
            "--workspace --all-targets".to_owned(),
            "--workspace --exclude t".to_owned(),
        );
        assert_eq!(selections("\"aarch64-unknown-linux-gnu\""), [expected]);
    }

    #[test]
    fn the_host_is_not_checked_twice() {
        assert_eq!(selections(&format!("\"{HOST_TARGET}\"")), []);
    }

    #[test]
    fn a_target_without_code_is_left_out() {
        let files = r#"
            # file: rust-toolchain.toml
            [toolchain]
            targets = ["thumbv7em-none-eabihf"]
            # file: Cargo.toml
            [package]
            name = "a"
            # file: src/lib.rs
        "#;
        let repository = sample_repository::parse(files);
        assert_eq!(LintScope::find_all(&repository).len(), 1);
    }
}
