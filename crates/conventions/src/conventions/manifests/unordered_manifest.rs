use crate::manifest_layout::{Key, ManifestLayout, Section};
use crate::version_sort;
use crate::violation::Violation;
use repository::Repository;
use std::cmp::Ordering;

pub fn check(repository: &Repository) -> Vec<Violation> {
    let mut violations = Vec::new();
    for manifest in &repository.manifests {
        let sections = ManifestLayout::new(&manifest.file.text).sections;
        let mut report = |line, message: &str| {
            violations.push(Violation::on_line(&manifest.file.path, line, message));
        };
        let named = sections.iter().filter(|section| !section.name.is_empty());
        if let Some(package) = named.skip(1).find(|section| section.name == "package") {
            report(
                package.line,
                "`[package]` が先頭にありません。先頭に移動してください。",
            );
        }
        for section in &sections {
            if let Some(key) = first_unordered(section) {
                report(key.line, &message(section, key));
            }
        }
    }
    violations
}

fn message(section: &Section, key: &Key) -> String {
    let order = if section.name == "package" {
        "`name`、`version`、その他（名前順）、`description` の順"
    } else {
        "名前順"
    };
    format!("`{}` の位置が違います。{order}に並べてください。", key.name)
}

fn first_unordered(section: &Section) -> Option<&Key> {
    let rank = |name: &str| match name {
        "name" if section.name == "package" => 0,
        "version" if section.name == "package" => 1,
        "description" if section.name == "package" => 3,
        _ => 2,
    };
    let is_unordered = |pair: &&[Key]| {
        let (first, second) = (&pair[0].name, &pair[1].name);
        let order = rank(first).cmp(&rank(second));
        order.then_with(|| version_sort::compare(first, second)) == Ordering::Greater
    };
    section
        .keys
        .windows(2)
        .find(is_unordered)
        .map(|pair| &pair[1])
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn a_comment_after_a_header_is_not_part_of_its_name() {
        let example = r#"
            # file: Cargo.toml
            [package] # see [the book]
            name = "a"
            version = "1.0.0"
            edition = "2024"
        "#;
        let found = sample_report::places(example, "unordered-manifest");
        assert_eq!(found, [""; 0]);
    }

    #[test]
    fn package_comes_first_and_keys_are_sorted() {
        let example = r#"
            # file: a/Cargo.toml
            [dependencies]
            b = "1"
            a = "1"

            [package]
            name = "a"
            edition = "2024"
            version = "1.0.0"
            # file: b/Cargo.toml
            [package] # note
            name = "b"
            version = "1.0.0"
            edition.workspace = true
            license = "MIT"
            description = "text"

            [dependencies]
            "log" = "1"
            serde.workspace = true
            serde_json.workspace = true
            toml = "1"
        "#;
        let found = sample_report::places(example, "unordered-manifest");
        assert_eq!(
            found,
            ["a/Cargo.toml:3", "a/Cargo.toml:5", "a/Cargo.toml:8"]
        );
    }
}
