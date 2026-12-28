use crate::{TomlFile, relative_path};
use std::path::PathBuf;
use toml::Table;

#[derive(Debug)]
pub struct Manifest {
    pub file: TomlFile,
}

impl Manifest {
    #[must_use]
    pub fn package_table(&self) -> Option<&Table> {
        self.file.table_at("package")
    }

    #[must_use]
    pub fn package_name(&self) -> Option<&str> {
        self.file.text_at("package", "name")
    }

    pub(crate) fn workspace_table(&self) -> Option<&Table> {
        self.file.table_at("workspace")
    }

    pub(crate) fn named_workspace_dir(&self) -> Option<PathBuf> {
        let path = self.file.text_at("package", "workspace")?;
        Some(relative_path::resolve(&self.file.dir, path))
    }
}
