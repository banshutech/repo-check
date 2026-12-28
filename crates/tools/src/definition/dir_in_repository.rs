use repository::Workspace;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirInRepository(PathBuf);

impl DirInRepository {
    pub fn new(path: &Path) -> Self {
        Self(path.to_owned())
    }

    pub fn root() -> Self {
        Self(PathBuf::new())
    }

    pub fn of_workspace(workspace: &Workspace<'_>) -> Self {
        Self::new(&workspace.root.file.dir)
    }

    pub fn is_root(&self) -> bool {
        *self == Self::root()
    }

    pub fn as_path(&self) -> &Path {
        &self.0
    }

    pub fn path_to(&self, path_from_root: &str) -> String {
        let back = "../".repeat(self.0.components().count());
        format!("{back}{path_from_root}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_go_back_to_the_root_first() {
        let dir = DirInRepository::new(Path::new("c/fuzz"));
        assert_eq!(dir.path_to("target"), "../../target");
        assert_eq!(DirInRepository::root().path_to("target"), "target");
        assert!(DirInRepository::root().is_root() && !dir.is_root());
    }
}
