use crate::{Manifest, Repository};

#[derive(Debug)]
pub struct Workspace<'repository> {
    pub root: &'repository Manifest,
    pub packages: Vec<&'repository Manifest>,
}

impl Workspace<'_> {
    fn has(&self, manifest: &Manifest) -> bool {
        let mut packages = self.packages.iter();
        packages.any(|package| package.file.path == manifest.file.path)
    }
}

impl Repository {
    #[must_use]
    pub fn workspaces(&self) -> Vec<Workspace<'_>> {
        let mut found: Vec<Workspace<'_>> = self
            .workspace_roots()
            .map(|root| Workspace {
                root,
                packages: root.find_members(&self.manifests),
            })
            .collect();
        for manifest in &self.manifests {
            let is_alone = !found.iter().any(|workspace| workspace.has(manifest));
            if manifest.package_table().is_some() && is_alone {
                found.push(Workspace {
                    root: manifest,
                    packages: vec![manifest],
                });
            }
        }
        found.sort_by(|first, second| first.root.file.dir.cmp(&second.root.file.dir));
        found
    }

    #[must_use]
    pub fn joined_workspace(&self, manifest: &Manifest) -> Option<&Manifest> {
        let mut workspaces = self.workspaces().into_iter();
        let joined = workspaces.find(|workspace| workspace.has(manifest))?;
        joined.root.workspace_table().map(|_| joined.root)
    }

    #[must_use]
    pub fn expected_workspace(&self, manifest: &Manifest) -> Option<&Manifest> {
        if let Some(dir) = manifest.named_workspace_dir() {
            return self.workspace_roots().find(|root| root.file.dir == dir);
        }
        self.workspace_roots()
            .filter(|root| root.file.path != manifest.file.path)
            .filter(|root| manifest.file.dir.starts_with(&root.file.dir))
            .max_by_key(|root| root.file.dir.components().count())
    }

    fn workspace_roots(&self) -> impl Iterator<Item = &Manifest> {
        self.manifests
            .iter()
            .filter(|manifest| manifest.workspace_table().is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn a_package_outside_every_workspace_is_a_workspace_of_its_own() {
        let repository = Repository::from_sample(
            r#"
            # file: Cargo.toml
            [workspace]
            members = ["crates/*"]
            # file: crates/a/Cargo.toml
            [package]
            name = "a"
            # file: crates/ab/Cargo.toml
            [package]
            name = "ab"
            # file: tool/Cargo.toml
            [package]
            name = "tool"
            "#,
        );
        let found: Vec<(&Path, Vec<&str>)> = repository
            .workspaces()
            .into_iter()
            .map(|workspace| {
                let packages = workspace.packages.into_iter();
                let names: Vec<&str> = packages.filter_map(Manifest::package_name).collect();
                (workspace.root.file.dir.as_path(), names)
            })
            .collect();
        let expected = [
            (Path::new(""), vec!["a", "ab"]),
            (Path::new("tool"), vec!["tool"]),
        ];
        assert_eq!(found, expected);
        assert!(
            repository
                .joined_workspace(&repository.manifests[3])
                .is_none()
        );
    }
}
