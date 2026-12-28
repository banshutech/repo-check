use super::python_project::PythonProject;
use super::{python_file, uv};
use crate::definition::check::{Check, SuccessCondition};

const NO_TESTS_WERE_FOUND: i32 = 5;

const DEFAULT_OPTIONS: &[&str] = &[
    "addopts=",
    "norecursedirs=*.egg .* _darcs build CVS dist node_modules venv {arch}",
    "python_classes=Test",
    "python_files=test_*.py *_test.py",
    "python_functions=test",
    "testpaths=",
];

pub fn check(project: &PythonProject) -> Option<Check> {
    if project.files.is_empty() {
        return None;
    }
    let mut check = uv::build_check(project, "Python のテスト", "pytest --ignore=target");
    if !project.files.iter().any(|path| python_file::is_test(path)) {
        check.success_condition = SuccessCondition::ExitCodes(&[0, NO_TESTS_WERE_FOUND]);
    }
    for option in DEFAULT_OPTIONS {
        check = check.with_argument(format!("--override-ini={option}"));
    }
    for dir in &project.nested_dirs {
        let dir = project.path_from_project(dir).display();
        check = check.with_argument(format!("--ignore={dir}"));
    }
    Some(check)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    fn checks(paths: &[&str]) -> Vec<Option<Check>> {
        let projects = PythonProject::find_all(&sample_repository::with_files(paths));
        projects.iter().map(check).collect()
    }

    fn arguments(check: Option<&Check>) -> &[String] {
        check.map_or(&[], |check| &check.arguments)
    }

    #[test]
    fn a_project_with_tests_must_run_some() {
        let may_have_none = |path: &str| {
            let checks = checks(&["pyproject.toml", path]);
            let check = checks[0].as_ref().expect("the project has a file");
            matches!(check.success_condition, SuccessCondition::ExitCodes([0, 5]))
        };
        assert!(may_have_none("a.py") && !may_have_none("tests/test_a.py"));
    }

    #[test]
    fn a_project_without_files_has_no_tests() {
        assert!(checks(&["pyproject.toml"])[0].is_none());
    }

    #[test]
    fn settings_of_the_project_do_not_hide_tests() {
        let checks = checks(&["pyproject.toml", "a.py"]);
        let arguments = arguments(checks[0].as_ref());
        for option in [
            "addopts=",
            "python_functions=test",
            "python_files=test_*.py *_test.py",
        ] {
            let expected = format!("--override-ini={option}");
            assert!(arguments.contains(&expected), "{arguments:?}");
        }
    }

    #[test]
    fn nested_projects_run_their_own_tests() {
        let paths = [
            "a.py",
            "a/b c/a.py",
            "a/b c/pyproject.toml",
            "pyproject.toml",
        ];
        let checks = checks(&paths);
        let ignored = "--ignore=a/b c".to_owned();
        assert!(arguments(checks[0].as_ref()).contains(&ignored));
        assert!(!arguments(checks[1].as_ref()).contains(&ignored));
    }
}
