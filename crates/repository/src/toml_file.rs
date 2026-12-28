use crate::{LineNumber, TextFile};
use std::path::PathBuf;
use toml::de::Error;
use toml::{Table, Value};

#[derive(Debug)]
pub struct TomlFile {
    pub path: PathBuf,
    pub dir: PathBuf,
    pub table: Table,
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
        Ok(Self {
            dir: file.path.parent().unwrap_or(&file.path).to_owned(),
            table: text.parse().map_err(syntax_error)?,
            path: file.path,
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
}
