use std::ffi::OsStr;
use std::path::Path;

#[must_use]
pub fn is_rust(path: &Path) -> bool {
    path.extension() == Some(OsStr::new("rs"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_files_by_their_names() {
        assert!(is_rust(Path::new("a/b.rs")) && !is_rust(Path::new("rs")));
    }
}
