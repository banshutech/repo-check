use super::oxlint;
use super::typescript_project::TypeScriptProject;
use crate::definition::check::Check;
use crate::definition::generated_file::GeneratedFile;

const SETTINGS_NAME: &str = "conventions.json";

pub fn check(project: &TypeScriptProject) -> Option<Check> {
    oxlint::build_check(project, "TypeScript のコーディング規約", SETTINGS_NAME)
}

pub fn list_generated_files() -> Vec<GeneratedFile> {
    let script = include_str!("../../../../typescript/conventions.ts");
    vec![
        GeneratedFile::new(SETTINGS_NAME, include_str!("conventions.json")),
        GeneratedFile::new("conventions.js", include_str!("conventions.js")),
        GeneratedFile::new("conventions.ts", script),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    #[test]
    fn the_conventions_have_their_own_settings() {
        let paths = ["a/b.ts", "a/bun.lock", "c/bun.lock"];
        let projects = TypeScriptProject::find_all(&sample_repository::with_files(&paths));
        let check_of_files = check(&projects[0]).expect("the project has a file");
        let settings = "../target/repo-check/conventions.json".to_owned();
        assert!(check_of_files.arguments.contains(&settings));
        assert!(check(&projects[1]).is_none());
    }
}
