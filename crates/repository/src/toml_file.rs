use crate::{LineNumber, TextFile};
use std::collections::BTreeMap;
use std::path::PathBuf;
use toml::de::{DeTable, DeValue, Error};
use toml::{Table, Value};

#[derive(Debug)]
pub struct TomlFile {
    pub path: PathBuf,
    pub dir: PathBuf,
    pub text: String,
    pub table: Table,
    lines: BTreeMap<Vec<String>, LineNumber>,
}

#[derive(Debug, thiserror::Error)]
#[error("{message}")]
pub struct TomlSyntaxError {
    pub path: PathBuf,
    pub line: LineNumber,
    pub message: String,
}

impl TomlFile {
    pub(crate) fn parse(file: TextFile) -> Result<Self, TomlSyntaxError> {
        let text = &file.text;
        let syntax_error = |error: Error| TomlSyntaxError {
            path: file.path.clone(),
            line: LineNumber::at_offset(text, error.span().map_or(0, |span| span.start)),
            message: error.message().to_owned(),
        };
        let mut lines = BTreeMap::new();
        let positions = DeTable::parse(text).map_err(syntax_error)?;
        collect_lines(positions.get_ref(), &[], text, &mut lines);
        Ok(Self {
            dir: file.path.parent().unwrap_or(&file.path).to_owned(),
            table: text.parse().map_err(syntax_error)?,
            path: file.path,
            text: file.text,
            lines,
        })
    }

    #[must_use]
    pub fn table_at(&self, section: &str) -> Option<&Table> {
        section
            .split('.')
            .try_fold(&self.table, |table, key| table.get(key)?.as_table())
    }

    pub fn text_at(&self, section: &str, key: &str) -> Option<&str> {
        self.table_at(section)?.get(key).and_then(Value::as_str)
    }

    #[must_use]
    pub fn line_of(&self, keys: &[&str]) -> LineNumber {
        for count in (1..=keys.len()).rev() {
            if let Some(line) = self.line_where_written(&keys[..count]) {
                return line;
            }
        }
        let package = self.line_where_written(&["package"]);
        let workspace = self.line_where_written(&["workspace"]);
        package.or(workspace).unwrap_or(LineNumber::FIRST)
    }

    fn line_where_written(&self, keys: &[&str]) -> Option<LineNumber> {
        let keys: Vec<String> = keys.iter().map(ToString::to_string).collect();
        self.lines.get(&keys).copied()
    }
}

fn collect_lines(
    table: &DeTable<'_>,
    parents: &[String],
    text: &str,
    lines: &mut BTreeMap<Vec<String>, LineNumber>,
) {
    for (key, value) in table {
        let keys = [parents, &[key.get_ref().to_string()]].concat();
        if let DeValue::Table(inner) = value.get_ref() {
            collect_lines(inner, &keys, text, lines);
        } else if let DeValue::Array(items) = value.get_ref() {
            for (index, item) in items.iter().enumerate() {
                if let DeValue::Table(inner) = item.get_ref() {
                    let keys = [keys.as_slice(), &[index.to_string()]].concat();
                    collect_lines(inner, &keys, text, lines);
                    lines.insert(keys, LineNumber::at_offset(text, item.span().start));
                }
            }
        }
        lines.insert(keys, LineNumber::at_offset(text, key.span().start));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Repository;

    #[test]
    fn finds_lines_in_the_tables_of_an_array() {
        let text = "\u{feff}[[bin]]\nname = \"a\"\n\n[[bin]]\nname = \"b\"\ntest = false\n";
        let repository = Repository::from_files(vec![TextFile::new("Cargo.toml", text)]);
        let line = |keys: &[&str]| repository.manifests[0].file.line_of(keys).get();
        assert_eq!(line(&["bin", "0", "name"]), 2);
        assert_eq!(line(&["bin", "1", "test"]), 6);
        assert_eq!(line(&["bin", "1", "path"]), 4);
    }

    #[test]
    fn finds_lines_of_keys_and_of_the_tables_around_them() {
        let repository = Repository::from_sample(
            r#"
            # file: Cargo.toml
            [package]
            name = "a"
            edition.workspace = true

            [dependencies.serde]
            version = "1"
            [target.'cfg(target_os = "linux")'.dependencies]
            libc = "0.2"
            [lints]
            workspace = true
            # file: nested/Cargo.toml
            # note
            [workspace]
            members = []
            "#,
        );
        let manifest = &repository.manifests[0].file;
        let other = &repository.manifests[1].file;
        assert_eq!(
            manifest.line_of(&["package", "edition"]),
            LineNumber::new(3)
        );
        assert_eq!(
            manifest.line_of(&["dependencies", "serde"]),
            LineNumber::new(5)
        );
        let target = [
            "target",
            "cfg(target_os = \"linux\")",
            "dependencies",
            "libc",
        ];
        assert_eq!(manifest.line_of(&target), LineNumber::new(8));
        assert_eq!(manifest.line_of(&["lints", "clippy"]), LineNumber::new(9));
        assert_eq!(manifest.line_of(&["workspace"]), LineNumber::new(1));
        assert_eq!(other.line_of(&["lints"]), LineNumber::new(2));
    }
}
