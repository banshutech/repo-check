use std::path::Path;

pub fn is_python(path: &Path) -> bool {
    let extension = path.extension();
    extension.is_some_and(|extension| {
        ["ipynb", "py", "pyi"]
            .iter()
            .any(|python| extension == *python)
    })
}

pub fn is_notebook(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension == "ipynb")
}

pub fn is_test(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    is_in_tests(path)
        && (name.starts_with("test_") || name.ends_with("_test.py"))
        && name.ends_with(".py")
}

pub fn is_in_tests(path: &Path) -> bool {
    path.iter().any(|dir| dir == "test" || dir == "tests")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pytest_finds_tests_by_their_names() {
        let is_test = |path: &str| is_test(Path::new(path));
        assert!(is_test("tests/test_a.py") && is_test("tests/x/a_test.py"));
        assert!(!is_test("a.py") && !is_test("src/test_tools.py") && !is_test("tests/a.py"));
    }
}
