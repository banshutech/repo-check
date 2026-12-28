use crate::violation::Violation;
use repository::Repository;

pub fn check(repository: &Repository) -> Vec<Violation> {
    let mut violations = Vec::new();
    for manifest in &repository.manifests {
        let name = manifest.package_name().unwrap_or_default();
        let words: Vec<&str> = name.split(['-', '_']).collect();
        let is_rust = |word: Option<&&str>| matches!(word, Some(&("rs" | "rust")));
        if words.len() > 1 && (is_rust(words.first()) || is_rust(words.last())) {
            let line = manifest.file.line_of(&["package", "name"]);
            let message = "パッケージ名に `rs` か `rust` が付いています。削除してください。";
            violations.push(Violation::on_line(&manifest.file.path, line, message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn only_the_first_and_last_words_are_checked() {
        let example = r#"
            # file: a/Cargo.toml
            [package]
            name = "json-rs"
            # file: b/Cargo.toml
            [package]
            name = "rust_json"
            # file: d/Cargo.toml
            [package]
            name = "rust"
            # file: c/Cargo.toml
            [package]
            name = "trust-rust-crate"
        "#;
        let found = sample_report::places(example, "rust-in-package-name");
        assert_eq!(found, ["a/Cargo.toml:2", "b/Cargo.toml:2"]);
    }
}
