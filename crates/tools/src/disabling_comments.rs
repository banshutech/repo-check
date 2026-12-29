use crate::python::python_file;
use crate::python::python_project::PythonProject;
use crate::{Error, github_actions};
use repository::{LineNumber, Repository};
use std::fmt::{self, Display, Formatter};
use std::fs;
use std::path::{Path, PathBuf};

const RUFF_MARKS: &[&str] = &["fmt:", "isort:", "ruff: isort:", "yapf:"];

type IsDisabling = fn(&str) -> bool;

#[derive(Debug)]
pub struct DisablingComment {
    path: PathBuf,
    line: LineNumber,
}

impl Display for DisablingComment {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let (path, line) = (self.path.display(), self.line);
        let message = "コメントで検査を無効にしています。コードを修正してください。";
        write!(formatter, "{path}:{line}: {message}")
    }
}

pub fn find(root: &Path, repository: &Repository) -> Result<Vec<DisablingComment>, Error> {
    let mut found = Vec::new();
    for (path, is_disabling) in list_searched_files(repository) {
        let text = fs::read(root.join(&path)).map_err(|source| Error::Read {
            path: path.clone(),
            source,
        })?;
        for line in find_lines(is_disabling, &String::from_utf8_lossy(&text)) {
            let path = path.clone();
            found.push(DisablingComment { path, line });
        }
    }
    Ok(found)
}

fn list_searched_files(repository: &Repository) -> Vec<(PathBuf, IsDisabling)> {
    let mut files: Vec<(PathBuf, IsDisabling)> = Vec::new();
    for path in &repository.paths {
        if github_actions::is_workflow(path) {
            files.push((path.clone(), disables_shellcheck));
        }
    }
    for project in PythonProject::find_all(repository) {
        let paths = project.files.into_iter();
        let notebooks = paths.filter(|path| python_file::is_notebook(path));
        files.extend(notebooks.map(|path| (path, disables_ruff as IsDisabling)));
    }
    files
}

fn disables_ruff(comment: &str) -> bool {
    RUFF_MARKS.iter().any(|mark| comment.starts_with(mark))
}

fn disables_shellcheck(comment: &str) -> bool {
    let mut words = comment.split_whitespace();
    words.next() == Some("shellcheck") && words.any(|word| word.starts_with("disable"))
}

fn find_lines(is_disabling: IsDisabling, text: &str) -> Vec<LineNumber> {
    let mut found = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let mut comments = line.split('#').skip(1).map(str::trim_start);
        if comments.any(is_disabling) {
            found.push(LineNumber::from_index(index));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    #[test]
    fn comments_that_turn_a_check_off_are_found() {
        let text = "# fmt: off\n# a note about fmt\n# ruff: isort: off\n";
        assert_eq!(find_lines(disables_ruff, text), [1, 3].map(LineNumber::new));
        let text = "# shellcheck disable=SC2086\n# fmt:\n";
        assert_eq!(find_lines(disables_shellcheck, text), [LineNumber::FIRST]);
        let text = "# shellcheck shell=bash disable=SC2086\n#shellcheck  disable=SC2086\n";
        assert_eq!(
            find_lines(disables_shellcheck, text),
            [1, 2].map(LineNumber::new)
        );
    }

    #[test]
    fn a_file_in_another_encoding_is_read_too() {
        let root = testing::create_directory();
        let text = b"# \x82\xa0\n# fmt: off\n";
        fs::write(root.path().join("a.ipynb"), text).expect("the root is writable");
        let repository = sample_repository::with_files(&["pyproject.toml", "a.ipynb"]);
        let found = find(root.path(), &repository).expect("the file exists");
        let found: Vec<String> = found.iter().map(ToString::to_string).collect();
        assert_eq!(found.len(), 1);
        assert!(found[0].starts_with("a.ipynb:2: "), "{found:?}");
    }

    #[test]
    fn only_workflows_and_notebooks_of_projects_are_searched() {
        let paths = [
            ".github/workflows/ci.yml",
            "a.yml",
            "api/a.ipynb",
            "api/a.pyi",
            "api/pyproject.toml",
            "scripts/b.ipynb",
        ];
        let files = list_searched_files(&sample_repository::with_files(&paths)).into_iter();
        let files: Vec<PathBuf> = files.map(|(path, _)| path).collect();
        let expected = [".github/workflows/ci.yml", "api/a.ipynb"];
        assert_eq!(files, expected.map(PathBuf::from));
    }
}
