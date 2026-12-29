use super::typescript_file;
use super::typescript_project::TypeScriptProject;
use crate::definition::check::Check;

pub fn check(project: &TypeScriptProject) -> Option<Check> {
    let mut files = project.files.iter();
    let has_tests = files.any(|path| typescript_file::is_test(path));
    if project.files.is_empty() || !(project.has_test_script || has_tests) {
        return None;
    }
    let name = "TypeScript のテスト";
    Some(Check::new(name, &project.dir, "bun run test"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    fn has_check(files: &str) -> bool {
        let projects = TypeScriptProject::find_all(&sample_repository::parse(files));
        check(&projects[0]).is_some()
    }

    #[test]
    fn a_project_runs_its_own_script() {
        let script = "# file: a/package.json\n{\"scripts\": {\"test\": \"vitest run\"}}\n";
        let project = "# file: a/bun.lock\n# file: a/b.ts\n";
        assert!(has_check(&format!("{project}{script}")));
        assert!(!has_check(project));
        assert!(!has_check(&format!("# file: a/bun.lock\n{script}")));
    }

    #[test]
    fn a_script_of_another_package_is_not_used() {
        let script = "# file: a/package.json\n{\"scripts\": {\"test\": \"vitest run\"}}\n";
        assert!(!has_check(&format!(
            "# file: bun.lock\n# file: b.ts\n{script}"
        )));
    }

    #[test]
    fn tests_without_a_script_are_not_forgotten() {
        assert!(has_check("# file: bun.lock\n# file: a.test.ts\n"));
    }
}
