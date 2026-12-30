use std::ffi::OsStr;
use std::path::Path;

pub(crate) fn is_read(path: &Path) -> bool {
    is_checked(path) || is_package_json(path)
}

pub(crate) fn is_checked(path: &Path) -> bool {
    is_rust(path) || is_checked_toml(path)
}

#[must_use]
pub fn is_rust(path: &Path) -> bool {
    path.extension() == Some(OsStr::new("rs"))
}

#[must_use]
pub fn is_manifest(path: &Path) -> bool {
    path.file_name() == Some(OsStr::new("Cargo.toml"))
}

#[must_use]
pub fn is_cargo_config(path: &Path) -> bool {
    path.ends_with(".cargo/config.toml") || path.ends_with(".cargo/config")
}

pub(crate) fn is_root_rust_toolchain(path: &Path) -> bool {
    path == Path::new("rust-toolchain.toml")
}

#[must_use]
pub fn is_python_project(path: &Path) -> bool {
    path.file_name() == Some(OsStr::new("pyproject.toml"))
}

#[must_use]
pub fn is_package_json(path: &Path) -> bool {
    path.file_name() == Some(OsStr::new("package.json"))
}

#[must_use]
pub fn is_checked_toml(path: &Path) -> bool {
    is_manifest(path)
        || is_cargo_config(path)
        || is_root_rust_toolchain(path)
        || is_python_project(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_files_by_their_names() {
        assert!(is_cargo_config(Path::new("a/.cargo/config.toml")));
        assert!(!is_cargo_config(Path::new("config.toml")));
        assert!(is_manifest(Path::new("a/Cargo.toml")) && is_rust(Path::new("a/b.rs")));
        assert!(is_root_rust_toolchain(Path::new("rust-toolchain.toml")));
        assert!(!is_root_rust_toolchain(Path::new("a/rust-toolchain.toml")));
        assert!(is_python_project(Path::new("a/pyproject.toml")));
        assert!(is_package_json(Path::new("a/package.json")));
        assert!(!is_manifest(Path::new("a/MyCargo.toml")) && !is_rust(Path::new("rs")));
    }
}
