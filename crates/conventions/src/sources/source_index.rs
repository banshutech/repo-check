use super::source_summary::SourceSummary;
use super::{FileKind, FilePlace, PublicMethod, TraitImpl};
use crate::syntax::SyntaxTree;
use repository::{CargoTarget, Manifest, Repository, TargetKind, test_names};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub struct SourceIndex<'repository> {
    repository: &'repository Repository,
    summaries: BTreeMap<&'repository Path, SourceSummary>,
    places: BTreeMap<PathBuf, FilePlace>,
    trait_impls: BTreeMap<&'repository Path, Vec<TraitImpl>>,
    public_methods: BTreeMap<&'repository Path, Vec<PublicMethod>>,
}

impl<'repository> SourceIndex<'repository> {
    pub fn new(
        repository: &'repository Repository,
        trees: &BTreeMap<&'repository Path, SyntaxTree>,
    ) -> Self {
        let summaries = trees.iter();
        let summaries = summaries.map(|(path, tree)| (*path, SourceSummary::new(tree)));
        let mut index = Self {
            repository,
            summaries: summaries.collect(),
            places: BTreeMap::new(),
            trait_impls: BTreeMap::new(),
            public_methods: BTreeMap::new(),
        };
        for manifest in &repository.manifests {
            index.add_package(manifest);
        }
        for (path, summary) in &index.summaries {
            let dir = package_dir(repository, path);
            let impls = index.trait_impls.entry(dir).or_default();
            impls.extend(summary.trait_impls.iter().cloned());
            let methods = index.public_methods.entry(dir).or_default();
            methods.extend(summary.public_methods.iter().cloned());
        }
        index
    }

    fn add_package(&mut self, manifest: &Manifest) {
        let is_test_package = test_names::is_test_dir(&manifest.file.dir);
        let mut targets = self.repository.cargo_targets(manifest);
        targets.sort_by_key(|target| target.kind);
        for target in targets {
            let is_test = matches!(target.kind, TargetKind::Test | TargetKind::Bench);
            self.add_target(&target, is_test || is_test_package);
        }
    }

    fn add_target(&mut self, target: &CargoTarget<'_>, is_test: bool) {
        for (path, is_test_module) in self.files_of(&target.root) {
            let place = FilePlace {
                kind: target.kind.into(),
                is_crate_root: path == target.root,
                is_test: is_test || is_test_module,
            };
            let known = self.places.get(&path);
            if known.is_none_or(|known| known.is_test && !place.is_test) {
                self.places.insert(path, place);
            }
        }
    }

    fn files_of(&self, root: &Path) -> BTreeMap<PathBuf, bool> {
        let mut found = BTreeMap::new();
        let mut to_visit = vec![(root.to_owned(), false)];
        while let Some((path, is_test)) = to_visit.pop() {
            let Some(summary) = self.summaries.get(path.as_path()) else {
                continue;
            };
            if found.get(&path).is_some_and(|known| is_test || !known) {
                continue;
            }
            for child in &summary.children {
                let files = child.possible_files(&path, path == root);
                let is_test = is_test || child.is_test;
                to_visit.extend(files.into_iter().map(|file| (file, is_test)));
            }
            found.insert(path, is_test);
        }
        found
    }

    pub fn has_tests(&self, root: &Path) -> bool {
        let files = self.files_of(root);
        let mut summaries = files
            .keys()
            .filter_map(|path| self.summaries.get(path.as_path()));
        summaries.any(|summary| summary.has_tests)
    }

    pub fn is_in_a_target(&self, path: &Path) -> bool {
        self.places.contains_key(path)
    }

    pub fn place_of(&self, path: &Path) -> FilePlace {
        let place = self.places.get(path).copied();
        place.unwrap_or_else(|| self.guess_place(path))
    }

    fn guess_place(&self, path: &Path) -> FilePlace {
        let dir = package_dir(self.repository, path);
        let is_in_src = path.starts_with(dir.join("src"));
        let kind = if !is_in_src {
            FileKind::Other
        } else if self.has_library(path) {
            FileKind::Library
        } else {
            FileKind::Binary
        };
        let folder = if is_in_src { Some(dir) } else { path.parent() };
        FilePlace {
            kind,
            is_crate_root: false,
            is_test: folder.is_some_and(test_names::is_test_dir),
        }
    }

    fn has_library(&self, path: &Path) -> bool {
        let package = self.repository.package_of(path);
        package.is_some_and(|package| {
            let targets = self.repository.cargo_targets(package);
            targets
                .iter()
                .any(|target| target.kind == TargetKind::Library)
        })
    }

    pub fn trait_impls_in(&self, path: &Path) -> &[TraitImpl] {
        let summary = self.summaries.get(path);
        summary.map_or(&[], |summary| &summary.trait_impls)
    }

    pub fn trait_impls_near(&self, path: &Path) -> &[TraitImpl] {
        &self.trait_impls[package_dir(self.repository, path)]
    }

    pub fn public_methods_near(&self, path: &Path) -> &[PublicMethod] {
        &self.public_methods[package_dir(self.repository, path)]
    }
}

fn package_dir<'repository>(repository: &'repository Repository, path: &Path) -> &'repository Path {
    let package = repository.package_of(path);
    package.map_or(Path::new(""), |package| &package.file.dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use repository::TextFile;

    fn describe(files: &str, paths: &[&str]) -> Vec<String> {
        let samples = testing::parse_files(files).into_iter();
        let files = samples.map(|sample| TextFile::new(sample.path, &sample.text));
        let repository = Repository::from_files(files.collect());
        let trees = repository.rust_files.iter().map(|(path, file)| {
            let tree = SyntaxTree::parse(&file.text).expect("the text is Rust");
            (path.as_path(), tree)
        });
        let index = SourceIndex::new(&repository, &trees.collect());
        let describe = |path: &&str| {
            let place = index.place_of(Path::new(path));
            let root = if place.is_crate_root { " root" } else { "" };
            let test = if place.is_test { " test" } else { "" };
            format!("{path}: {:?}{root}{test}", place.kind)
        };
        paths.iter().map(describe).collect()
    }

    #[test]
    fn a_file_belongs_to_the_target_that_declares_it() {
        let files = r#"
            // file: Cargo.toml
            [package]
            name = "a"
            // file: build.rs
            // file: src/lib.rs
            pub mod shapes;
            #[cfg(test)]
            mod fixtures;
            // file: src/shapes.rs
            mod circle;
            // file: src/shapes/circle.rs
            // file: src/fixtures.rs
            mod inner;
            // file: src/fixtures/inner.rs
            // file: src/main.rs
            mod args;
            mod test;
            // file: src/args.rs
            // file: src/test.rs
            // file: src/forgotten.rs
            // file: tests/api.rs
            mod common;
            // file: tests/common/mod.rs
        "#;
        let expected = [
            "build.rs: Other root",
            "src/lib.rs: Library root",
            "src/shapes/circle.rs: Library",
            "src/fixtures/inner.rs: Library test",
            "src/main.rs: Binary root",
            "src/args.rs: Binary",
            "src/test.rs: Binary",
            "src/forgotten.rs: Library",
            "tests/api.rs: Other root test",
            "tests/common/mod.rs: Other test",
        ];
        let paths = expected.map(|text| text.split(':').next().unwrap_or_default());
        assert_eq!(describe(files, &paths), expected);
    }

    #[test]
    fn a_module_used_by_code_and_tests_is_not_test_code() {
        let files = r#"
            // file: Cargo.toml
            [package]
            name = "a"
            // file: src/lib.rs
            #[cfg(test)]
            mod shared;
            // file: src/main.rs
            mod shared;
            // file: src/shared.rs
        "#;
        let found = describe(files, &["src/shared.rs"]);
        assert_eq!(found, ["src/shared.rs: Binary"]);
    }

    #[test]
    fn a_package_in_a_folder_for_tests_is_test_code() {
        let files = r#"
            // file: testing/a/Cargo.toml
            [package]
            name = "a"
            // file: testing/a/src/lib.rs
            // file: scripts/tests/run.rs
        "#;
        let found = describe(files, &["testing/a/src/lib.rs", "scripts/tests/run.rs"]);
        let expected = [
            "testing/a/src/lib.rs: Library root test",
            "scripts/tests/run.rs: Other test",
        ];
        assert_eq!(found, expected);
    }
}
