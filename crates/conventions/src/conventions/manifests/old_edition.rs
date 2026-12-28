use crate::violation::Violation;
use repository::{Repository, toml_values};
use toml::Value;

const MESSAGE: &str = "`edition` が 2024 ではありません。`edition = \"2024\"` に変更してください。";

pub fn check(repository: &Repository) -> Vec<Violation> {
    let mut violations = Vec::new();
    for manifest in &repository.manifests {
        let mut report =
            |line| violations.push(Violation::on_line(&manifest.file.path, line, MESSAGE));
        let is_new = |edition: &Value| {
            edition.as_str() == Some("2024") || toml_values::is_inherited(edition)
        };
        let shared = manifest.file.table_at("workspace.package");
        if shared
            .and_then(|shared| shared.get("edition"))
            .is_some_and(|edition| !is_new(edition))
        {
            report(manifest.file.line_of(&["workspace", "package", "edition"]));
        }
        let package = manifest.package_table();
        if package.is_some_and(|package| !package.get("edition").is_some_and(is_new)) {
            report(manifest.file.line_of(&["package", "edition"]));
        }
        for target in manifest.all_target_tables() {
            let edition = target.table.get("edition");
            if edition.is_some_and(|edition| !is_new(edition)) {
                report(target.line(manifest, "edition"));
            }
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn checks_packages_and_the_workspace_they_inherit_from() {
        let example = r#"
            # file: Cargo.toml
            [workspace]
            members = ["a", "b", "c"]

            [workspace.package]
            edition = "2021"
            # file: a/Cargo.toml
            [package]
            name = "a"
            edition.workspace = true
            # file: b/Cargo.toml
            [package]
            name = "b"
            edition = "2018"
            # file: c/Cargo.toml
            [package]
            name = "c"
        "#;
        let found = sample_report::places(example, "old-edition");
        assert_eq!(found, ["Cargo.toml:5", "b/Cargo.toml:3", "c/Cargo.toml:1"]);
    }

    #[test]
    fn a_target_has_no_older_edition_of_its_own() {
        let example = r#"
            # file: Cargo.toml
            [package]
            name = "a"
            edition = "2024"
            [lib]
            edition = "2018"
            [[bin]]
            name = "b"
            edition = "2024"
            [[bin]]
            name = "c"
            edition = "2021"
        "#;
        let found = sample_report::places(example, "old-edition");
        assert_eq!(found, ["Cargo.toml:5", "Cargo.toml:11"]);
    }
}
