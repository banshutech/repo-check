use std::path::Path;

pub fn is_typescript(path: &Path) -> bool {
    let extension = path.extension();
    extension.is_some_and(|extension| {
        ["cts", "mts", "ts", "tsx"]
            .iter()
            .any(|typescript| extension == *typescript)
    })
}

pub fn is_test(path: &Path) -> bool {
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    is_typescript(path) && (name.ends_with(".test") || name.ends_with(".spec"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests_are_known_by_their_names() {
        let is_test = |path: &str| is_test(Path::new(path));
        assert!(is_test("a.test.ts") && is_test("a/b.spec.tsx"));
        assert!(!is_test("test.ts") && !is_test("tests/a.ts") && !is_test("a.test.js"));
    }

    #[test]
    fn typescript_is_known_by_its_extension() {
        let is_typescript = |path: &str| is_typescript(Path::new(path));
        assert!(is_typescript("a.ts") && is_typescript("a/b.d.mts") && is_typescript("a.tsx"));
        assert!(!is_typescript("a.js") && !is_typescript("ts") && !is_typescript("a.json"));
    }
}
