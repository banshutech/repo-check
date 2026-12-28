use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

#[must_use]
pub fn create_directory() -> TempDir {
    tempfile::tempdir().expect("the system has a temporary directory")
}

#[must_use]
pub fn create_repository() -> TempDir {
    let root = create_directory();
    run_git(root.path(), "init --quiet");
    root
}

pub fn run_git(root: &Path, arguments: &str) {
    let mut command = Command::new("git");
    let status = command
        .args(arguments.split(' '))
        .current_dir(root)
        .status();
    assert!(
        status.expect("git is installed").success(),
        "git {arguments}"
    );
}

pub fn write_file(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    let dir = path.parent().expect("the file is in a directory");
    fs::create_dir_all(dir).expect("the root is writable");
    fs::write(path, text).expect("the root is writable");
}
