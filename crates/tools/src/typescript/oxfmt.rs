use super::typescript_project::TypeScriptProject;
use super::{bun, ignore_file};
use crate::definition::check::Check;
use crate::definition::generated_file::GeneratedFile;
use crate::definition::scratch_dir;

const SETTINGS_NAME: &str = "oxfmt.json";

const TYPESCRIPT: &str = "**/*.{cts,mts,ts,tsx}";

pub fn check(project: &TypeScriptProject) -> Option<Check> {
    if project.files.is_empty() {
        return None;
    }
    let dir = project.dir.path_to(scratch_dir::PATH);
    let settings = format!("--disable-nested-config --config {dir}/{SETTINGS_NAME}");
    let ignored = format!("--ignore-path {dir}/{}", ignore_file::NAME);
    let command = format!("oxfmt --check {settings} {ignored} {TYPESCRIPT}");
    let mut check = bun::build_check(project, "TypeScript の整形", &command);
    for dir in &project.nested_dirs {
        check = check.with_argument(format!("!{}/**", project.path_from_project(dir)));
    }
    Some(check)
}

pub fn settings() -> GeneratedFile {
    GeneratedFile::new(SETTINGS_NAME, include_str!("oxfmt.json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    #[test]
    fn nested_projects_are_formatted_by_themselves() {
        let paths = ["a.ts", "b c/bun.lock", "b c/d.ts", "bun.lock"];
        let projects = TypeScriptProject::find_all(&sample_repository::with_files(&paths));
        let checks = projects.iter().filter_map(check);
        let checks: Vec<Vec<String>> = checks.map(|check| check.arguments).collect();
        let excluded = "!b c/**".to_owned();
        assert!(checks[0].contains(&excluded) && !checks[1].contains(&excluded));
        assert!(checks[1].contains(&"../target/repo-check/oxfmt.json".to_owned()));
    }

    #[test]
    fn a_project_without_typescript_is_not_formatted() {
        let projects = TypeScriptProject::find_all(&sample_repository::with_files(&["bun.lock"]));
        assert!(check(&projects[0]).is_none());
    }
}
