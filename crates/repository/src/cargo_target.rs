use crate::{Manifest, Repository, TargetTable, relative_path};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use toml::Value;

const DISCOVERED: [Discovery; 4] = [
    Discovery::new(TargetKind::Binary, "bin", "src/bin", "autobins"),
    Discovery::new(TargetKind::Example, "example", "examples", "autoexamples"),
    Discovery::new(TargetKind::Test, "test", "tests", "autotests"),
    Discovery::new(TargetKind::Bench, "bench", "benches", "autobenches"),
];

const LIBRARY_SWITCH: &str = "autolib";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TargetKind {
    Library,
    Binary,
    BuildScript,
    Example,
    Test,
    Bench,
}

#[derive(Debug)]
pub struct CargoTarget<'text> {
    pub kind: TargetKind,
    pub root: PathBuf,
    pub table: Option<TargetTable<'text>>,
}

#[derive(Debug)]
pub struct UnlistedTarget {
    pub kind: TargetKind,
    pub root: PathBuf,
    pub hidden_by: &'static str,
}

struct Discovery {
    kind: TargetKind,
    section: &'static str,
    dir: &'static str,
    switch: &'static str,
}

impl Discovery {
    const fn new(
        kind: TargetKind,
        section: &'static str,
        dir: &'static str,
        switch: &'static str,
    ) -> Self {
        Self {
            kind,
            section,
            dir,
            switch,
        }
    }
}

impl Repository {
    #[must_use]
    pub fn cargo_targets<'text>(&self, manifest: &'text Manifest) -> Vec<CargoTarget<'text>> {
        let mut found = Vec::new();
        found.extend(self.library(manifest));
        found.extend(self.build_script(manifest));
        for discovery in &DISCOVERED {
            let mut roots = Vec::new();
            for table in manifest.target_tables(discovery.section) {
                let root = self.listed_root(manifest, discovery, &table);
                roots.push(root.clone());
                found.push(CargoTarget {
                    kind: discovery.kind,
                    root,
                    table: Some(table),
                });
            }
            if is_on(manifest, discovery.switch) {
                let mut discovered = self.discover_roots(manifest, discovery);
                discovered.retain(|root| !roots.contains(root));
                found.extend(discovered.into_iter().map(|root| CargoTarget {
                    kind: discovery.kind,
                    root,
                    table: None,
                }));
            }
        }
        found
    }

    #[must_use]
    pub fn unlisted_targets(&self, manifest: &Manifest) -> Vec<UnlistedTarget> {
        let listed = self.cargo_targets(manifest);
        let mut found = Vec::new();
        let library = manifest.file.dir.join("src/lib.rs");
        let has_library = manifest.file.table.contains_key("lib");
        if !has_library
            && !is_on(manifest, LIBRARY_SWITCH)
            && self.rust_files.contains_key(&library)
        {
            found.push(UnlistedTarget {
                kind: TargetKind::Library,
                root: library,
                hidden_by: LIBRARY_SWITCH,
            });
        }
        for discovery in DISCOVERED {
            let mut roots = self.discover_roots(manifest, &discovery);
            roots.retain(|root| !listed.iter().any(|target| target.root == *root));
            found.extend(roots.into_iter().map(|root| UnlistedTarget {
                kind: discovery.kind,
                root,
                hidden_by: discovery.switch,
            }));
        }
        found
    }

    fn library<'text>(&self, manifest: &'text Manifest) -> Option<CargoTarget<'text>> {
        let table = manifest.target_tables("lib").pop();
        let path = table.as_ref().and_then(|table| table.text("path"));
        let root = relative_path::resolve(&manifest.file.dir, path.unwrap_or("src/lib.rs"));
        let is_there = table.is_some() || is_on(manifest, LIBRARY_SWITCH);
        (is_there && self.rust_files.contains_key(&root)).then_some(CargoTarget {
            kind: TargetKind::Library,
            root,
            table,
        })
    }

    fn build_script<'text>(&self, manifest: &'text Manifest) -> Option<CargoTarget<'text>> {
        let path = manifest.file.text_at("package", "build");
        let root = relative_path::resolve(&manifest.file.dir, path.unwrap_or("build.rs"));
        (is_on(manifest, "build") && self.rust_files.contains_key(&root)).then_some(CargoTarget {
            kind: TargetKind::BuildScript,
            root,
            table: None,
        })
    }

    fn listed_root(
        &self,
        manifest: &Manifest,
        discovery: &Discovery,
        table: &TargetTable<'_>,
    ) -> PathBuf {
        if let Some(path) = table.text("path") {
            return relative_path::resolve(&manifest.file.dir, path);
        }
        let name = table.text("name").unwrap_or_default();
        let main = manifest.file.dir.join("src/main.rs");
        let is_main = discovery.kind == TargetKind::Binary && manifest.package_name() == Some(name);
        if is_main && self.rust_files.contains_key(&main) {
            return main;
        }
        let dir = manifest.file.dir.join(discovery.dir);
        let file = dir.join(format!("{name}.rs"));
        if self.rust_files.contains_key(&file) {
            file
        } else {
            dir.join(name).join("main.rs")
        }
    }

    fn discover_roots(&self, manifest: &Manifest, discovery: &Discovery) -> Vec<PathBuf> {
        let dir = manifest.file.dir.join(discovery.dir);
        let main = manifest.file.dir.join("src/main.rs");
        let is_root = |path: &&PathBuf| {
            let is_main = discovery.kind == TargetKind::Binary && **path == main;
            is_main || path.strip_prefix(&dir).is_ok_and(is_target_root)
        };
        self.rust_files.keys().filter(is_root).cloned().collect()
    }
}

fn is_on(manifest: &Manifest, switch: &str) -> bool {
    let package = manifest.package_table();
    let switch = package.and_then(|package| package.get(switch));
    switch.and_then(Value::as_bool) != Some(false)
}

fn is_target_root(path_in_dir: &Path) -> bool {
    let names: Vec<&OsStr> = path_in_dir.iter().collect();
    match names.as_slice() {
        [_] => true,
        [_, file] => *file == "main.rs",
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roots(repository: &Repository) -> Vec<(TargetKind, String)> {
        let targets = repository
            .cargo_targets(&repository.manifests[0])
            .into_iter();
        let roots = targets.map(|target| {
            let root = target.root.to_string_lossy().replace('\\', "/");
            (target.kind, root)
        });
        roots.collect()
    }

    #[test]
    fn targets_are_discovered_by_their_place() {
        let repository = Repository::from_sample(
            r#"
            # file: Cargo.toml
            [package]
            name = "a"
            # file: build.rs
            # file: src/lib.rs
            # file: src/main.rs
            # file: src/other.rs
            # file: src/bin/tool.rs
            # file: src/bin/big/main.rs
            # file: src/bin/big/part.rs
            # file: tests/api.rs
            # file: tests/common/mod.rs
            # file: examples/demo/main.rs
            # file: benches/speed.rs
            "#,
        );
        let expected = [
            (TargetKind::Library, "src/lib.rs"),
            (TargetKind::BuildScript, "build.rs"),
            (TargetKind::Binary, "src/bin/big/main.rs"),
            (TargetKind::Binary, "src/bin/tool.rs"),
            (TargetKind::Binary, "src/main.rs"),
            (TargetKind::Example, "examples/demo/main.rs"),
            (TargetKind::Test, "tests/api.rs"),
            (TargetKind::Bench, "benches/speed.rs"),
        ];
        let expected = expected.map(|(kind, root)| (kind, root.to_owned()));
        assert_eq!(roots(&repository), expected);
    }

    #[test]
    fn the_manifest_may_name_targets_and_turn_discovery_off() {
        let repository = Repository::from_sample(
            r#"
            # file: Cargo.toml
            [package]
            name = "a"
            build = "tools/gen.rs"
            autobins = false
            autolib = false
            [lib]
            path = "lib/root.rs"
            [[bin]]
            name = "a"
            [[test]]
            name = "api"
            path = "./checks/api.rs"
            # file: tools/gen.rs
            # file: lib/root.rs
            # file: src/main.rs
            # file: src/bin/hidden.rs
            # file: checks/api.rs
            "#,
        );
        let expected = [
            (TargetKind::Library, "lib/root.rs"),
            (TargetKind::BuildScript, "tools/gen.rs"),
            (TargetKind::Binary, "src/main.rs"),
            (TargetKind::Test, "checks/api.rs"),
        ];
        let expected = expected.map(|(kind, root)| (kind, root.to_owned()));
        assert_eq!(roots(&repository), expected);
        let unlisted = repository.unlisted_targets(&repository.manifests[0]);
        let unlisted: Vec<(&Path, &str)> = unlisted
            .iter()
            .map(|target| (target.root.as_path(), target.hidden_by))
            .collect();
        assert_eq!(unlisted, [(Path::new("src/bin/hidden.rs"), "autobins")]);
    }
}
