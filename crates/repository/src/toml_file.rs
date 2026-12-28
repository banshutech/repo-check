use crate::{LineNumber, TextFile};
use std::path::PathBuf;
use toml::Table;

#[derive(Debug, thiserror::Error)]
#[error("{message}")]
pub struct TomlSyntaxError {
    pub path: PathBuf,
    pub line: LineNumber,
    pub message: String,
}

pub(crate) fn find_syntax_error(file: &TextFile) -> Option<TomlSyntaxError> {
    let text = &file.text;
    let error = text.parse::<Table>().err()?;
    Some(TomlSyntaxError {
        path: file.path.clone(),
        line: LineNumber::at_offset(text, error.span().map_or(0, |span| span.start)),
        message: error.message().to_owned(),
    })
}
