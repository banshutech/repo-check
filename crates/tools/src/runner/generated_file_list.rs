use crate::definition::generated_file::GeneratedFile;
use crate::{github_actions, markdown, python, rust, typescript};
use repository::Repository;

pub fn list_generated_files(repository: &Repository) -> Vec<GeneratedFile> {
    let mut files = vec![github_actions::no_settings(), markdown::rumdl::settings()];
    files.extend(python::checks::list_generated_files(repository));
    files.extend(typescript::checks::list_generated_files());
    files.extend(rust::checks::list_generated_files(repository));
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    #[test]
    fn every_file_is_generated_once() {
        let files = r#"
            # file: Cargo.toml
            [package]
            name = "a"
            license = "MIT"
            # file: py/pyproject.toml
            # file: py/a.py
        "#;
        let files = list_generated_files(&sample_repository::parse(files));
        let mut names: Vec<&str> = files.iter().map(|file| file.name.as_str()).collect();
        names.sort_unstable();
        let expected = [
            "actionlint.yaml",
            "basedpyright-1-py.json",
            "basedpyright.json",
            "clippy.toml",
            "conventions.js",
            "conventions.json",
            "conventions.py",
            "conventions.ts",
            "deny.toml",
            "oxfmt.json",
            "oxlint.json",
            "ruff-1-py/files.txt",
            "ruff-1-py/pyproject.toml",
            "ruff.toml",
            "rumdl.toml",
            "rustfmt.toml",
            "typescript-ignore",
        ];
        assert_eq!(names, expected);
        let deny = files.iter().find(|file| file.name == "deny.toml");
        assert!(deny.is_some_and(|file| file.text.contains("crate = \"a\"")));
    }
}
