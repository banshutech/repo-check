use crate::{LineNumber, Manifest};
use toml::{Table, Value};

#[derive(Debug)]
pub struct TargetTable<'text> {
    pub table: &'text Table,
    keys: Vec<String>,
}

impl TargetTable<'_> {
    #[must_use]
    pub fn text(&self, key: &str) -> Option<&str> {
        self.table.get(key).and_then(Value::as_str)
    }

    pub fn line(&self, manifest: &Manifest, key: &str) -> LineNumber {
        let keys = self.keys.iter().map(String::as_str);
        let keys: Vec<&str> = keys.chain([key]).collect();
        manifest.file.line_of(&keys)
    }
}

impl Manifest {
    #[must_use]
    pub fn all_target_tables(&self) -> Vec<TargetTable<'_>> {
        let sections = ["lib", "bin", "test", "example", "bench"].into_iter();
        sections
            .flat_map(|section| self.target_tables(section))
            .collect()
    }

    #[must_use]
    pub fn target_tables(&self, section: &str) -> Vec<TargetTable<'_>> {
        let written = self.file.table.get(section);
        let mut found = Vec::new();
        if let Some(table) = written.and_then(Value::as_table) {
            found.push(TargetTable {
                table,
                keys: vec![section.to_owned()],
            });
        }
        let listed = written.and_then(Value::as_array).into_iter().flatten();
        for (index, target) in listed.enumerate() {
            if let Some(table) = target.as_table() {
                found.push(TargetTable {
                    table,
                    keys: vec![section.to_owned(), index.to_string()],
                });
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use crate::Repository;

    #[test]
    fn targets_know_their_lines() {
        let repository = Repository::from_sample(
            r#"
            # file: Cargo.toml
            [lib]
            test = false
            [[bin]]
            name = "a"
            [[bin]]
            name = "b"
            test = false
            "#,
        );
        let manifest = &repository.manifests[0];
        let lines = |section: &str| -> Vec<usize> {
            let targets = manifest.target_tables(section).into_iter();
            targets
                .map(|target| target.line(manifest, "test").get())
                .collect()
        };
        assert_eq!(lines("lib"), [2]);
        assert_eq!(lines("bin"), [3, 7]);
        assert_eq!(lines("example"), [0; 0]);
    }
}
