use crate::{LineNumber, Manifest};

#[derive(Debug)]
pub struct Lint<'text> {
    pub name: String,
    pub level: Option<&'text str>,
    keys: Vec<&'text str>,
}

impl Lint<'_> {
    pub fn line(&self, manifest: &Manifest) -> LineNumber {
        manifest.file.line_of(&self.keys)
    }
}

impl Manifest {
    #[must_use]
    pub fn lints(&self) -> Vec<Lint<'_>> {
        let mut found = Vec::new();
        for section in ["lints", "workspace.lints"] {
            for (tool, lints) in self.file.table_at(section).into_iter().flatten() {
                for (name, setting) in lints.as_table().into_iter().flatten() {
                    found.push(Lint {
                        name: full_name(tool, name),
                        level: setting.get("level").unwrap_or(setting).as_str(),
                        keys: section.split('.').chain([tool.as_str(), name]).collect(),
                    });
                }
            }
        }
        found
    }
}

fn full_name(tool: &str, name: &str) -> String {
    if tool == "rust" {
        name.to_owned()
    } else {
        format!("{tool}::{name}")
    }
}

#[cfg(test)]
mod tests {
    use crate::Repository;

    #[test]
    fn a_level_is_written_alone_or_in_a_table() {
        let repository = Repository::from_sample(
            r#"
            # file: Cargo.toml
            [lints.rust]
            unused = "allow"
            [workspace.lints.clippy]
            float_cmp = { level = "warn", priority = 1 }
            "#,
        );
        let manifest = &repository.manifests[0];
        let lints = manifest.lints().into_iter();
        let lints = lints.map(|lint| {
            let line = lint.line(manifest).get();
            (lint.name, lint.level, line)
        });
        let lints: Vec<(String, Option<&str>, usize)> = lints.collect();
        let expected = [
            ("unused".to_owned(), Some("allow"), 2),
            ("clippy::float_cmp".to_owned(), Some("warn"), 4),
        ];
        assert_eq!(lints, expected);
    }
}
