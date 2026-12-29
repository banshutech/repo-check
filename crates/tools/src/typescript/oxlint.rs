use super::bun;
use super::typescript_project::TypeScriptProject;
use crate::definition::check::Check;
use crate::definition::generated_file::GeneratedFile;
use crate::definition::scratch_dir;

const SETTINGS_NAME: &str = "oxlint.json";

const JAVASCRIPT: &str = "**/*.{cjs,js,jsx,mjs}";

pub fn check(project: &TypeScriptProject) -> Option<Check> {
    if project.files.is_empty() {
        return None;
    }
    let settings = project
        .dir
        .path_to(&format!("{}/{SETTINGS_NAME}", scratch_dir::PATH));
    let options = "--type-aware --disable-nested-config --deny-warnings";
    let command = format!("oxlint {options} --config {settings} --ignore-pattern {JAVASCRIPT}");
    let mut check = bun::build_check(project, "TypeScript の lint", &command);
    for dir in &project.nested_dirs {
        check = check.with_argument("--ignore-pattern".to_owned());
        check = check.with_argument(format!("/{}/**", project.path_from_project(dir)));
    }
    Some(check)
}

pub fn settings() -> GeneratedFile {
    GeneratedFile::new(SETTINGS_NAME, include_str!("oxlint.json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    fn arguments_for(paths: &[&str]) -> Vec<Vec<String>> {
        let projects = TypeScriptProject::find_all(&sample_repository::with_files(paths));
        let checks = projects.iter().filter_map(check);
        checks.map(|check| check.arguments).collect()
    }

    #[test]
    fn settings_come_from_the_root() {
        let arguments = &arguments_for(&["a/b/bun.lock", "a/b/c.ts"])[0];
        assert!(arguments.contains(&"../../target/repo-check/oxlint.json".to_owned()));
    }

    #[test]
    fn nested_projects_are_checked_by_themselves() {
        let paths = ["a.ts", "b c/bun.lock", "b c/d.ts", "bun.lock"];
        let arguments = arguments_for(&paths);
        let ignored = "/b c/**".to_owned();
        assert!(arguments[0].contains(&ignored) && !arguments[1].contains(&ignored));
    }

    #[test]
    fn a_project_without_typescript_is_not_checked() {
        assert!(arguments_for(&["a.js", "bun.lock"]).is_empty());
    }
}
