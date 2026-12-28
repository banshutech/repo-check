use crate::definition::generated_file::GeneratedFile;
use crate::{github_actions, rust};
use repository::Repository;

pub fn list_generated_files(repository: &Repository) -> Vec<GeneratedFile> {
    let mut files = vec![github_actions::no_settings()];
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
        "#;
        let files = list_generated_files(&sample_repository::parse(files));
        let mut names: Vec<&str> = files.iter().map(|file| file.name.as_str()).collect();
        names.sort_unstable();
        let expected = [
            "actionlint.yaml",
            "clippy.toml",
            "deny.toml",
            "rustfmt.toml",
        ];
        assert_eq!(names, expected);
        let deny = files.iter().find(|file| file.name == "deny.toml");
        assert!(deny.is_some_and(|file| file.text.contains("crate = \"a\"")));
    }
}
