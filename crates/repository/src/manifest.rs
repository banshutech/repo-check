use crate::TomlFile;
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
}
