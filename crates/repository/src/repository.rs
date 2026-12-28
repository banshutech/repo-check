use crate::{Error, TextFile, TomlSyntaxError, file_names, git, toml_file};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Default)]
pub struct Repository {
    pub paths: Vec<PathBuf>,
    pub rust_files: BTreeMap<PathBuf, TextFile>,
    pub non_utf8_files: Vec<PathBuf>,
    pub toml_syntax_errors: Vec<TomlSyntaxError>,
}

impl Repository {
    pub fn read(root: &Path) -> Result<Self, Error> {
        let mut paths = git::list_files(root)?;
        paths.sort();
        let mut files = Vec::new();
        let mut non_utf8_files = Vec::new();
        let checked = paths.iter().filter(|path| file_names::is_checked(path));
        for path in checked {
            match TextFile::read(root, path)? {
                Some(file) => files.push(file),
                None => non_utf8_files.push(path.clone()),
            }
        }
        Ok(Self {
            paths,
            non_utf8_files,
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

    fn add(&mut self, file: TextFile) {
        self.paths.push(file.path.clone());
        if file_names::is_rust(&file.path) {
            self.rust_files.insert(file.path.clone(), file);
        } else if file_names::is_manifest(&file.path) {
            let error = toml_file::find_syntax_error(&file);
            self.toml_syntax_errors.extend(error);
        }
    }

    #[must_use]
    pub fn count_checked_files(&self) -> usize {
        let paths = self.paths.iter();
        paths.filter(|path| file_names::is_checked(path)).count()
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
        for path in ["src/lib.rs", "Cargo.toml", "README.md"] {
            testing::write_file(root, path, "");
        }
        let shift_jis = b"const A: &str = \"\x82\xa0\";\n";
        fs::write(root.join("old.rs"), shift_jis).expect("the root is writable");
        let repository = Repository::read(root).expect("the directory is a repository");
        let expected = ["Cargo.toml", "README.md", "old.rs", "src/lib.rs"];
        assert_eq!(repository.paths, expected.map(PathBuf::from));
        assert_eq!(repository.rust_files.len(), 1);
        assert_eq!(repository.non_utf8_files, [PathBuf::from("old.rs")]);
    }
}
