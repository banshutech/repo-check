use crate::python::python_project::PythonProject;
use crate::{Error, github_actions};
use repository::{LineNumber, Repository};
use std::fmt::{self, Display, Formatter};
use std::fs;
use std::path::{Path, PathBuf};

const PYTHON_MARKS: &[&str] = &["fmt:", "isort:", "pyright:", "ruff: isort:", "yapf:"];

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
        for path in project.files {
            files.push((path, disables_a_python_tool));
        }
    }
    files
}

fn disables_a_python_tool(comment: &str) -> bool {
    let is_strict = comment.trim_end() == "pyright: strict";
    !is_strict && PYTHON_MARKS.iter().any(|mark| comment.starts_with(mark))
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
        let text = "x = f()  # pyright: ignore\n# fmt: off\n# a note about fmt\n";
        assert_eq!(
            find_lines(disables_a_python_tool, text),
            [1, 2].map(LineNumber::new)
        );
        let text = "# isort: skip_file\n# ruff: isort: off\n";
        assert_eq!(
            find_lines(disables_a_python_tool, text),
            [1, 2].map(LineNumber::new)
        );
        let text = "# pyright: strict\n# pyright: basic\n";
        let second_line = [LineNumber::new(2)];
        assert_eq!(find_lines(disables_a_python_tool, text), second_line);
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
        fs::write(root.path().join("a.py"), text).expect("the root is writable");
        let repository = sample_repository::with_files(&["pyproject.toml", "a.py"]);
        let found = find(root.path(), &repository).expect("the file exists");
        let found: Vec<String> = found.iter().map(ToString::to_string).collect();
        assert_eq!(found.len(), 1);
        assert!(found[0].starts_with("a.py:2: "), "{found:?}");
    }

    #[test]
    fn only_workflows_and_python_projects_are_searched() {
        let paths = [
            ".github/workflows/ci.yml",
            "a.yml",
            "api/a.ipynb",
            "api/a.pyi",
            "api/pyproject.toml",
            "scripts/b.py",
        ];
        let files = list_searched_files(&sample_repository::with_files(&paths)).into_iter();
        let files: Vec<PathBuf> = files.map(|(path, _)| path).collect();
        let expected = [".github/workflows/ci.yml", "api/a.ipynb", "api/a.pyi"];
        assert_eq!(files, expected.map(PathBuf::from));
    }
}
