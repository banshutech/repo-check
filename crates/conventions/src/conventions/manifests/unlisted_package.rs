use crate::violation::Violation;
use repository::Repository;

pub fn check(repository: &Repository) -> Vec<Violation> {
    let mut violations = Vec::new();
    for manifest in &repository.manifests {
        if manifest.package_table().is_none() || repository.joined_workspace(manifest).is_some() {
            continue;
        }
        if let Some(root) = repository.expected_workspace(manifest)
            && !root.excludes(&manifest.file.dir)
        {
            let line = manifest.file.line_of(&["package"]);
            let message = format!(
                "ワークスペースに登録されていません。`{}` の `members` か `exclude` に追加してください。",
                root.file.path.display()
            );
            violations.push(Violation::on_line(&manifest.file.path, line, &message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn reports_packages_that_are_neither_members_nor_excluded() {
        let example = r#"
            # file: Cargo.toml
            [workspace]
            members = ["crates/*"]
            exclude = ["vendor"]
            # file: crates/a/Cargo.toml
            [package]
            name = "a"
            # file: vendor/v/Cargo.toml
            [package]
            name = "v"
            # file: fuzz/Cargo.toml
            [package]
            name = "fuzz"

            [workspace]
            # file: tools/t/Cargo.toml
            [package]
            name = "t"
            # file: fuzz/inner/Cargo.toml
            [package]
            name = "inner"
        "#;
        let paths = sample_report::places(example, "unlisted-package");
        assert_eq!(paths, ["fuzz/inner/Cargo.toml:1", "tools/t/Cargo.toml:1"]);
    }
}
