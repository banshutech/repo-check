use crate::Error;
use std::fs;
use std::path::{Path, PathBuf};

const BYTE_ORDER_MARK: char = '\u{feff}';

#[derive(Debug, Clone)]
pub struct TextFile {
    pub path: PathBuf,
    pub text: String,
}

impl TextFile {
    pub fn new(path: impl Into<PathBuf>, text: &str) -> Self {
        let text = text.strip_prefix(BYTE_ORDER_MARK).unwrap_or(text);
        Self {
            path: path.into(),
            text: text.to_owned(),
        }
    }

    pub(crate) fn read(root: &Path, path: &Path) -> Result<Option<Self>, Error> {
        let bytes = fs::read(root.join(path)).map_err(|source| Error::Read {
            path: path.to_owned(),
            source,
        })?;
        let text = String::from_utf8(bytes).ok();
        Ok(text.map(|text| Self::new(path, &text)))
    }
}
