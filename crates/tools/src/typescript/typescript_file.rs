use std::path::Path;

pub fn is_typescript(path: &Path) -> bool {
    let extension = path.extension();
    extension.is_some_and(|extension| {
        ["cts", "mts", "ts", "tsx"]
            .iter()
            .any(|typescript| extension == *typescript)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typescript_is_known_by_its_extension() {
        let is_typescript = |path: &str| is_typescript(Path::new(path));
        assert!(is_typescript("a.ts") && is_typescript("a/b.d.mts") && is_typescript("a.tsx"));
        assert!(!is_typescript("a.js") && !is_typescript("ts") && !is_typescript("a.json"));
    }
}
