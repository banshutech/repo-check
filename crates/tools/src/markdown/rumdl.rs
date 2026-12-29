use crate::definition::check::Check;
use crate::definition::dir_in_repository::DirInRepository;
use crate::definition::generated_file::GeneratedFile;
use crate::definition::scratch_dir;
use repository::Repository;
use std::path::Path;

const SETTINGS_NAME: &str = "rumdl.toml";

pub fn check(repository: &Repository) -> Option<Check> {
    let mut paths = repository.paths.iter().filter(|path| is_markdown(path));
    let first = paths.next()?;
    let settings = format!("--config {}/{SETTINGS_NAME}", scratch_dir::PATH);
    let command = format!("rumdl check --no-cache {settings} --");
    let check = Check::new("Markdown の規約", &DirInRepository::root(), &command);
    let check = check.with_argument(first.display().to_string());
    Some(paths.fold(check, |check, path| {
        check.with_argument(path.display().to_string())
    }))
}

pub fn settings() -> GeneratedFile {
    GeneratedFile::new(SETTINGS_NAME, include_str!("rumdl.toml"))
}

fn is_markdown(path: &Path) -> bool {
    let extension = path.extension();
    extension.is_some_and(|extension| extension == "md" || extension == "markdown")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    #[test]
    fn every_markdown_file_is_checked_at_once() {
        let paths = ["README.md", "a.rs", "b c/d.markdown", "md"];
        let check = check(&sample_repository::with_files(&paths)).expect("there is Markdown");
        let arguments = check.arguments.iter();
        let files: Vec<&String> = arguments.skip_while(|argument| *argument != "--").collect();
        assert_eq!(files, ["--", "README.md", "b c/d.markdown"]);
    }

    #[test]
    fn a_repository_without_markdown_is_not_checked() {
        assert!(check(&sample_repository::with_files(&["a.rs"])).is_none());
    }
}
