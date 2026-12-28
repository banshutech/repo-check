use crate::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn path_from_root(dir: &Path) -> Result<PathBuf, Error> {
    match run(dir, "rev-parse", &["--show-prefix"]) {
        Ok(path) => Ok(PathBuf::from(path.trim_end_matches(['\r', '\n']))),
        Err(Error::GitFailure { message, .. }) => Err(Error::NoRepository { message }),
        Err(error) => Err(error),
    }
}

fn run(dir: &Path, subcommand: &str, options: &[&str]) -> Result<String, Error> {
    let output = Command::new("git")
        .arg(subcommand)
        .args(options)
        .current_dir(dir)
        .output()
        .map_err(|source| Error::GitStart { source })?;
    let subcommand = subcommand.to_owned();
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(Error::GitFailure {
            subcommand,
            message,
        });
    }
    String::from_utf8(output.stdout).map_err(|source| Error::NonUtf8Output { subcommand, source })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_root_has_an_empty_path() {
        let root = testing::create_repository();
        let root = root.path();
        testing::write_file(root, "a b/c/d.txt", "");
        let path = |dir: &Path| path_from_root(dir).expect("the folder is in a repository");
        assert_eq!(path(root), Path::new(""));
        assert_eq!(path(&root.join("a b/c")), Path::new("a b/c/"));
    }

    #[test]
    fn an_error_says_what_failed() {
        let dir = testing::create_directory();
        let error = path_from_root(dir.path()).expect_err("there is no repository");
        assert!(
            error.to_string().starts_with("git のリポジトリの"),
            "{error}"
        );
    }
}
