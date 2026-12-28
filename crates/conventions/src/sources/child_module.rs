use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildModule {
    pub names: Vec<String>,
    pub is_test: bool,
}

impl ChildModule {
    pub fn possible_files(&self, parent: &Path, is_crate_root: bool) -> [PathBuf; 2] {
        let is_index = is_crate_root || parent.ends_with("mod.rs");
        let mut path = if is_index {
            parent.with_file_name("")
        } else {
            parent.with_extension("")
        };
        path.extend(&self.names);
        [path.with_extension("rs"), path.join("mod.rs")]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_module_is_in_the_folder_of_its_parent() {
        let files = |parent: &str, is_crate_root: bool, names: &[&str]| {
            let module = ChildModule {
                names: names.iter().map(ToString::to_string).collect(),
                is_test: false,
            };
            module.possible_files(Path::new(parent), is_crate_root)
        };
        let expected = ["src/a.rs", "src/a/mod.rs"].map(PathBuf::from);
        assert_eq!(files("src/lib.rs", true, &["a"]), expected);
        let expected = ["src/b/a.rs", "src/b/a/mod.rs"].map(PathBuf::from);
        assert_eq!(files("src/b.rs", false, &["a"]), expected);
        assert_eq!(files("src/b/mod.rs", false, &["a"]), expected);
        assert_eq!(files("src/lib.rs", true, &["b", "a"]), expected);
        let expected = ["tests/a.rs", "tests/a/mod.rs"].map(PathBuf::from);
        assert_eq!(files("tests/api.rs", true, &["a"]), expected);
    }
}
