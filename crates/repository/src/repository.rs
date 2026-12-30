use crate::git::GitEntries;
use crate::{Error, Manifest, TextFile, TomlFile, TomlSyntaxError, file_names, git};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Default)]
pub struct Repository {
    pub paths: Vec<PathBuf>,
    pub submodules: Vec<PathBuf>,
    pub rust_files: BTreeMap<PathBuf, TextFile>,
    pub manifests: Vec<Manifest>,
    pub cargo_configs: Vec<TomlFile>,
    pub rust_toolchain: Option<TomlFile>,
    pub python_projects: Vec<TomlFile>,
    pub package_jsons: Vec<TextFile>,
    pub non_utf8_files: Vec<PathBuf>,
    pub toml_syntax_errors: Vec<TomlSyntaxError>,
}

impl Repository {
    pub fn read(root: &Path) -> Result<Self, Error> {
        let GitEntries {
            files: mut paths,
            submodules,
        } = git::list(root)?;
        paths.sort();
        let mut files = Vec::new();
        let mut non_utf8_files = Vec::new();
        let read = paths.iter().filter(|path| file_names::is_read(path));
        for path in read {
            match TextFile::read(root, path)? {
                Some(file) => files.push(file),
                None => non_utf8_files.push(path.clone()),
            }
        }
        Ok(Self {
            paths,
            non_utf8_files,
            submodules,
            ..Self::from_files(files)
        })
    }

    #[must_use]
    pub fn from_files(files: Vec<TextFile>) -> Self {
        let mut repository = Self::default();
        for file in files {
            repository.add(file);
        }
        repository
    }

    #[cfg(test)]
    pub(crate) fn from_sample(text: &str) -> Self {
        let samples = testing::parse_files(text).into_iter();
        let files = samples.map(|sample| TextFile::new(sample.path, &sample.text));
        Self::from_files(files.collect())
    }

    fn add(&mut self, file: TextFile) {
        self.paths.push(file.path.clone());
        if file_names::is_rust(&file.path) {
            self.rust_files.insert(file.path.clone(), file);
        } else if file_names::is_package_json(&file.path) {
            self.package_jsons.push(file);
        } else if file_names::is_checked_toml(&file.path) {
            match TomlFile::parse(file) {
                Ok(file) if file_names::is_manifest(&file.path) => {
                    self.manifests.push(Manifest { file });
                }
                Ok(file) if file_names::is_cargo_config(&file.path) => {
                    self.cargo_configs.push(file);
                }
                Ok(file) if file_names::is_root_rust_toolchain(&file.path) => {
                    self.rust_toolchain = Some(file);
                }
                Ok(file) => self.python_projects.push(file),
                Err(error) => self.toml_syntax_errors.push(error),
            }
        }
    }

    #[must_use]
    pub fn count_checked_files(&self) -> usize {
        let paths = self.paths.iter();
        paths.filter(|path| file_names::is_checked(path)).count()
    }

    #[must_use]
    pub fn package_of(&self, path: &Path) -> Option<&Manifest> {
        self.manifests
            .iter()
            .filter(|manifest| {
                manifest.package_table().is_some() && path.starts_with(&manifest.file.dir)
            })
            .max_by_key(|manifest| manifest.file.dir.components().count())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn reads_only_the_files_it_knows() {
        let root = testing::create_repository();
        let root = root.path();
        for path in [
            "src/lib.rs",
            "Cargo.toml",
            ".cargo/config.toml",
            "README.md",
            "package.json",
            "pyproject.toml",
            "rust-toolchain.toml",
        ] {
            testing::write_file(root, path, "");
        }
        let shift_jis = b"const A: &str = \"\x82\xa0\";\n";
        fs::write(root.join("old.rs"), shift_jis).expect("the root is writable");
        let repository = Repository::read(root).expect("the directory is a repository");
        let expected = [
            ".cargo/config.toml",
            "Cargo.toml",
            "README.md",
            "old.rs",
            "package.json",
            "pyproject.toml",
            "rust-toolchain.toml",
            "src/lib.rs",
        ];
        assert_eq!(repository.paths, expected.map(PathBuf::from));
        assert_eq!(repository.rust_files.len(), 1);
        assert_eq!(repository.manifests.len(), 1);
        assert_eq!(repository.cargo_configs.len(), 1);
        assert!(repository.rust_toolchain.is_some());
        assert_eq!(repository.python_projects.len(), 1);
        assert_eq!(repository.package_jsons.len(), 1);
        assert_eq!(repository.count_checked_files(), 6);
        assert_eq!(repository.non_utf8_files, [PathBuf::from("old.rs")]);
    }

    #[test]
    fn finds_the_nearest_package() {
        let repository = Repository::from_sample(
            r#"
            # file: Cargo.toml
            [workspace]
            # file: crates/a/Cargo.toml
            [package]
            name = "a"
            # file: crates/a/inner/Cargo.toml
            [package]
            name = "inner"
            # file: crates/ab/Cargo.toml
            [package]
            name = "ab"
            "#,
        );
        let name = |path: &str| {
            let package = repository.package_of(Path::new(path));
            package.and_then(Manifest::package_name)
        };
        assert_eq!(name("crates/a/src/lib.rs"), Some("a"));
        assert_eq!(name("crates/a/inner/src/lib.rs"), Some("inner"));
        assert_eq!(name("src/lib.rs"), None);
    }
}
