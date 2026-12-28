use crate::Manifest;
use toml::{Table, Value};

#[derive(Debug)]
pub struct TargetTable<'text> {
    pub table: &'text Table,
}

impl TargetTable<'_> {
    #[must_use]
    pub fn text(&self, key: &str) -> Option<&str> {
        self.table.get(key).and_then(Value::as_str)
    }
}

impl Manifest {
    #[must_use]
    pub fn target_tables(&self, section: &str) -> Vec<TargetTable<'_>> {
        let written = self.file.table.get(section);
        let mut found = Vec::new();
        if let Some(table) = written.and_then(Value::as_table) {
            found.push(TargetTable { table });
        }
        let listed = written.and_then(Value::as_array).into_iter().flatten();
        for target in listed {
            if let Some(table) = target.as_table() {
                found.push(TargetTable { table });
            }
        }
        found
    }
}
