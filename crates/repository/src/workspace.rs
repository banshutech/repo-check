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

    fn workspace_roots(&self) -> impl Iterator<Item = &Manifest> {
        self.manifests
            .iter()
            .filter(|manifest| manifest.workspace_table().is_some())
    }
}
