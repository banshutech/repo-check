use crate::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

const LINK_MODE: &str = "120000 ";

const SUBMODULE_MODE: &str = "160000 ";

#[derive(Debug)]
pub struct GitEntries {
    pub files: Vec<PathBuf>,
    pub submodules: Vec<PathBuf>,
}

pub fn path_from_root(dir: &Path) -> Result<PathBuf, Error> {
    match run(dir, "rev-parse", &["--show-prefix"]) {
        Ok(path) => Ok(PathBuf::from(path.trim_end_matches(['\r', '\n']))),
        Err(Error::GitFailure { message, .. }) => Err(Error::NoRepository { message }),
        Err(error) => Err(error),
    }
}

pub fn list(root: &Path) -> Result<GitEntries, Error> {
    let options = [
        "--cached",
        "--others",
        "--exclude-standard",
        "--deduplicate",
    ];
    let paths = list_entries(root, &options)?.into_iter();
    let tracked = list_entries(root, &["--stage"])?;
    let paths_with = |mode: &str| -> Vec<PathBuf> {
        let entries = tracked.iter().filter(|entry| entry.starts_with(mode));
        let paths = entries.filter_map(|entry| entry.split_once('\t'));
        paths.map(|(_, path)| PathBuf::from(path)).collect()
    };
    let links = paths_with(LINK_MODE);
    let is_file = |path: &PathBuf| {
        let metadata = root.join(path).symlink_metadata();
        metadata.is_ok_and(|metadata| metadata.is_file()) && !links.contains(path)
    };
    Ok(GitEntries {
        files: paths.map(PathBuf::from).filter(is_file).collect(),
        submodules: paths_with(SUBMODULE_MODE),
    })
}

fn list_entries(root: &Path, options: &[&str]) -> Result<Vec<String>, Error> {
    let entries = run(root, "ls-files", &[&["-z"], options].concat())?;
    let entries = entries.split_terminator('\0');
    Ok(entries.map(str::to_owned).collect())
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
    use std::fs;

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
    fn lists_every_file_that_git_tracks_or_will_track() {
        let root = testing::create_repository();
        let root = root.path();
        for path in ["src/.hidden/a.rs", "src/tracked.rs", "src/gone.rs"] {
            testing::write_file(root, path, "");
        }
        testing::run_git(root, "add .");
        fs::remove_file(root.join("src/gone.rs")).expect("the file exists");
        testing::write_file(root, ".gitignore", "/target\nsrc/tracked.rs\n");
        testing::write_file(root, "target/debug/out.rs", "");
        testing::write_file(root, "new/README.md", "");
        let mut paths = list(root).expect("the directory is a repository").files;
        paths.sort();
        let expected = [
            ".gitignore",
            "new/README.md",
            "src/.hidden/a.rs",
            "src/tracked.rs",
        ];
        assert_eq!(paths, expected.map(PathBuf::from));
    }

    #[test]
    fn links_and_submodules_are_not_files_of_the_repository() {
        let root = testing::create_repository();
        let root = root.path();
        testing::write_file(root, "a.txt", "");
        testing::write_file(root, "link.rs", "a.txt");
        testing::run_git(root, "add a.txt");
        let object = "0123456789012345678901234567890123456789";
        for (mode, path) in [(LINK_MODE, "link.rs"), (SUBMODULE_MODE, "libs/other")] {
            let mode = mode.trim_end();
            let entry = format!("update-index --add --cacheinfo {mode},{object},{path}");
            testing::run_git(root, &entry);
        }
        let entries = list(root).expect("the directory is a repository");
        assert_eq!(entries.files, [PathBuf::from("a.txt")]);
        assert_eq!(entries.submodules, [PathBuf::from("libs/other")]);
    }

    #[test]
    fn an_error_says_what_failed() {
        let dir = testing::create_directory();
        let error = path_from_root(dir.path()).expect_err("there is no repository");
        assert!(
            error.to_string().starts_with("git のリポジトリの"),
            "{error}"
        );
        let error = list(dir.path()).expect_err("there is no repository");
        assert!(error.to_string().starts_with("`git ls-files`"), "{error}");
    }
}
