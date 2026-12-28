use crate::{Manifest, relative_path, toml_values};
use globset::{Error, Glob, GlobBuilder, GlobSet};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

impl Manifest {
    #[must_use]
    pub fn excludes(&self, dir: &Path) -> bool {
        let is_under = |key: &str| {
            let mut dirs = self.workspace_dirs(key).into_iter();
            dirs.any(|listed| dir.starts_with(listed))
        };
        is_under("exclude") && !is_under("members")
    }

    pub(crate) fn find_members<'manifests>(
        &self,
        manifests: &'manifests [Manifest],
    ) -> Vec<&'manifests Manifest> {
        let listed = build_globs(&self.workspace_dirs("members"));
        let candidates = manifests
            .iter()
            .filter(|manifest| self.may_have_member(manifest));
        let mut candidates: Vec<&Manifest> = candidates.collect();
        let mut to_add = candidates.clone();
        to_add.retain(|manifest| {
            manifest.file.path == self.file.path || listed.is_match(&manifest.file.dir)
        });
        let mut members = BTreeSet::new();
        while let Some(member) = to_add.pop() {
            let is_new = members.insert(member.file.path.clone());
            if !is_new {
                continue;
            }
            for dependency in member.dependencies() {
                if let Some(dir) = dependency.dir(member, self) {
                    to_add.extend(
                        candidates
                            .iter()
                            .filter(|manifest| manifest.file.dir == dir),
                    );
                }
            }
        }
        candidates.retain(|manifest| members.contains(&manifest.file.path));
        candidates
    }

    fn workspace_dirs(&self, key: &str) -> Vec<PathBuf> {
        let listed = self
            .workspace_table()
            .and_then(|workspace| workspace.get(key));
        let dirs = toml_values::strings_in(listed).into_iter();
        dirs.map(|dir| relative_path::resolve(&self.file.dir, dir))
            .collect()
    }

    fn may_have_member(&self, manifest: &Manifest) -> bool {
        let is_another_root =
            manifest.file.path != self.file.path && manifest.workspace_table().is_some();
        let belongs_here = match manifest.named_workspace_dir() {
            Some(named) => named == self.file.dir,
            None => manifest.file.dir.starts_with(&self.file.dir),
        };
        let is_package = manifest.package_table().is_some();
        is_package && !is_another_root && belongs_here && !self.excludes(&manifest.file.dir)
    }
}

fn build_globs(patterns: &[PathBuf]) -> GlobSet {
    let globs = patterns.iter().map(|pattern| {
        let pattern = pattern.to_string_lossy().replace('\\', "/");
        GlobBuilder::new(&pattern).literal_separator(true).build()
    });
    let globs: Result<Vec<Glob>, Error> = globs.collect();
    globs.and_then(GlobSet::new).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Repository;

    fn members_of_the_root(files: &str) -> Vec<String> {
        let repository = Repository::from_sample(files);
        let members = repository.manifests[0].find_members(&repository.manifests);
        let members = members.into_iter().filter_map(Manifest::package_name);
        members.map(str::to_owned).collect()
    }

    #[test]
    fn follows_members_exclude_and_path_dependencies() {
        let files = r#"
            # file: Cargo.toml
            [workspace]
            members = ["crates/*"]
            exclude = ["crates/skip", "tools"]
            [workspace.dependencies]
            d = { path = "libs/d" }
            [package]
            name = "root"
            # file: crates/a/Cargo.toml
            [package]
            name = "a"
            [dependencies]
            b = { path = "../../libs/b" }
            # file: crates/skip/Cargo.toml
            [package]
            name = "skip"
            # file: crates/deep/inner/Cargo.toml
            [package]
            name = "deep"
            # file: libs/b/Cargo.toml
            [package]
            name = "b"
            [dev-dependencies]
            c = { path = "../c" }
            d.workspace = true
            # file: libs/c/Cargo.toml
            [package]
            name = "c"
            # file: libs/d/Cargo.toml
            [package]
            name = "d"
            # file: libs/unused/Cargo.toml
            [package]
            name = "unused"
            # file: tools/t/Cargo.toml
            [package]
            name = "t"
            # file: nested/Cargo.toml
            [workspace]
            [package]
            name = "nested"
        "#;
        assert_eq!(members_of_the_root(files), ["root", "a", "b", "c", "d"]);
    }

    #[test]
    fn a_member_listed_by_its_path_wins_over_exclude() {
        let files = r#"
            # file: Cargo.toml
            [workspace]
            members = ["crates/a", "tools/*"]
            exclude = ["crates", "tools/skip"]
            # file: crates/a/Cargo.toml
            [package]
            name = "a"
            # file: crates/b/Cargo.toml
            [package]
            name = "b"
            # file: tools/keep/Cargo.toml
            [package]
            name = "keep"
            # file: tools/skip/Cargo.toml
            [package]
            name = "skip"
        "#;
        assert_eq!(members_of_the_root(files), ["a", "keep"]);
    }

    #[test]
    fn a_package_outside_the_directory_joins_the_workspace_it_names() {
        let repository = Repository::from_sample(
            r#"
            # file: ws/Cargo.toml
            [workspace]
            members = ["../out", "../elsewhere", "in"]
            # file: ws/in/Cargo.toml
            [package]
            name = "in"
            # file: out/Cargo.toml
            [package]
            name = "out"
            workspace = "../ws"
            # file: Cargo.toml
            [workspace]
            members = []
            # file: elsewhere/Cargo.toml
            [package]
            name = "elsewhere"
            workspace = "../ws"
            # file: forgotten/Cargo.toml
            [package]
            name = "forgotten"
            workspace = "../ws"
            "#,
        );
        let expected = [
            ("in", Some("ws/Cargo.toml")),
            ("out", Some("ws/Cargo.toml")),
            ("elsewhere", Some("ws/Cargo.toml")),
            ("forgotten", None),
        ];
        for (name, root) in expected {
            let mut manifests = repository.manifests.iter();
            let manifest = manifests.find(|manifest| manifest.package_name() == Some(name));
            let manifest = manifest.expect("the package is in the repository");
            let found = repository
                .joined_workspace(manifest)
                .map(|root| root.file.path.as_path());
            assert_eq!(found, root.map(Path::new), "{name}");
        }
    }

    #[test]
    fn a_star_matches_one_directory() {
        let members = build_globs(&[PathBuf::from("crates/*")]);
        assert!(members.is_match("crates/a") && !members.is_match("crates/a/b"));
    }
}
