use crate::Error;
use crate::definition::generated_file::GeneratedFile;
use crate::definition::scratch_dir;
use std::path::{Path, PathBuf};
use std::{fs, io};

const COPY_OF_THE_REPOSITORY: &str = "repository";

pub fn prepare(root: &Path, generated: &[GeneratedFile], paths: &[PathBuf]) -> Result<(), Error> {
    recreate_copy_parent(root)?;
    let ignore = Path::new(scratch_dir::PATH).join(".gitignore");
    write(root, &ignore, "*\n")?;
    for file in generated {
        let path = Path::new(scratch_dir::PATH).join(&file.name);
        write(root, &path, &file.text)?;
    }
    for path in paths {
        copy(root, path)?;
    }
    Ok(())
}

fn recreate_copy_parent(root: &Path) -> Result<(), Error> {
    let path = PathBuf::from(scratch_dir::COPY_PARENT);
    let copy_parent = root.join(&path);
    if copy_parent.exists() {
        fs::remove_dir_all(&copy_parent).map_err(|source| {
            let path = path.clone();
            Error::Remove { path, source }
        })?;
    }
    fs::create_dir_all(copy_parent).map_err(write_error(&path))
}

fn write(root: &Path, path: &Path, text: &str) -> Result<(), Error> {
    let dir = path.with_file_name("");
    fs::create_dir_all(root.join(&dir)).map_err(write_error(&dir))?;
    fs::write(root.join(path), text).map_err(write_error(path))
}

fn copy(root: &Path, path: &Path) -> Result<(), Error> {
    let copy_dir = Path::new(scratch_dir::COPY_PARENT).join(COPY_OF_THE_REPOSITORY);
    let copy = copy_dir.join(path);
    let dir = copy.with_file_name("");
    fs::create_dir_all(root.join(&dir)).map_err(write_error(&dir))?;
    let copied = fs::copy(root.join(path), root.join(copy));
    copied.map(|_| ()).map_err(|source| Error::Copy {
        path: path.to_owned(),
        source,
    })
}

fn write_error(path: &Path) -> impl FnOnce(io::Error) -> Error {
    |source| Error::Write {
        path: path.to_owned(),
        source,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepares_the_target_directory() {
        let root = testing::create_repository();
        let root = root.path();
        testing::write_file(root, "target/repo-check/copy/old", "x");
        testing::write_file(root, "target/.gitignore", "!notes.md\n");
        testing::write_file(root, "below/new.txt", "x");
        let paths = [PathBuf::from("below/new.txt")];
        let generated = [GeneratedFile::new("a/b.toml", "b = 1\n")];
        prepare(root, &generated, &paths).expect("the root is writable");
        let copy_parent = root.join(scratch_dir::COPY_PARENT);
        assert!(!copy_parent.join("old").exists());
        assert!(copy_parent.join("repository/below/new.txt").exists());
        let written = |path: &str| fs::read_to_string(root.join(path)).unwrap_or_default();
        assert_eq!(written("target/.gitignore"), "!notes.md\n");
        assert_eq!(written("target/repo-check/.gitignore"), "*\n");
        assert_eq!(written("target/repo-check/a/b.toml"), "b = 1\n");
    }

    #[test]
    fn an_error_says_what_could_not_be_done() {
        let root = testing::create_directory();
        let root = root.path();
        let missing = [PathBuf::from("missing.txt")];
        let error = prepare(root, &[], &missing).expect_err("the file does not exist");
        assert_eq!(error.to_string(), "`missing.txt` をコピーできません");
        fs::remove_dir_all(root.join("target")).expect("the root is writable");
        testing::write_file(root, "target", "");
        let error = prepare(root, &[], &[]).expect_err("the directory is a file");
        assert!(error.to_string().ends_with("に書き込めません"), "{error}");
    }
}
