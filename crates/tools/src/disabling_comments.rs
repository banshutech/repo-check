use crate::{Error, github_actions};
use repository::{LineNumber, Repository};
use std::fmt::{self, Display, Formatter};
use std::fs;
use std::path::{Path, PathBuf};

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
    let paths = repository.paths.iter();
    let workflows = paths.filter(|path| github_actions::is_workflow(path));
    for path in workflows {
        let text = fs::read(root.join(path)).map_err(|source| Error::Read {
            path: path.clone(),
            source,
        })?;
        for line in find_lines(&String::from_utf8_lossy(&text)) {
            let path = path.clone();
            found.push(DisablingComment { path, line });
        }
    }
    Ok(found)
}

fn disables_shellcheck(comment: &str) -> bool {
    let mut words = comment.split_whitespace();
    words.next() == Some("shellcheck") && words.any(|word| word.starts_with("disable"))
}

fn find_lines(text: &str) -> Vec<LineNumber> {
    let mut found = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let mut comments = line.split('#').skip(1).map(str::trim_start);
        if comments.any(disables_shellcheck) {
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
        let text = "# shellcheck disable=SC2086\n# a note about shellcheck disable\n";
        assert_eq!(find_lines(text), [LineNumber::FIRST]);
        let text = "# shellcheck shell=bash disable=SC2086\n#shellcheck  disable=SC2086\n";
        assert_eq!(find_lines(text), [1, 2].map(LineNumber::new));
    }

    #[test]
    fn a_file_in_another_encoding_is_read_too() {
        let root = testing::create_directory();
        let path = ".github/workflows/ci.yml";
        testing::write_file(root.path(), path, "");
        let text = b"# \x82\xa0\n# shellcheck disable=SC2086\n";
        fs::write(root.path().join(path), text).expect("the root is writable");
        let repository = sample_repository::with_files(&["a.yml", path]);
        let found = find(root.path(), &repository).expect("the file exists");
        let found: Vec<String> = found.iter().map(ToString::to_string).collect();
        assert_eq!(found.len(), 1);
        assert!(found[0].contains("ci.yml:2: "), "{found:?}");
    }
}
