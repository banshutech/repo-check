use std::ffi::OsStr;
use std::path::Path;

pub(crate) fn is_checked(path: &Path) -> bool {
    is_rust(path) || is_manifest(path)
}

#[must_use]
pub fn is_rust(path: &Path) -> bool {
    path.extension() == Some(OsStr::new("rs"))
}

#[must_use]
pub fn is_manifest(path: &Path) -> bool {
    path.file_name() == Some(OsStr::new("Cargo.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_files_by_their_names() {
        assert!(is_manifest(Path::new("a/Cargo.toml")) && is_rust(Path::new("a/b.rs")));
        assert!(!is_manifest(Path::new("a/MyCargo.toml")) && !is_rust(Path::new("rs")));
    }
}
