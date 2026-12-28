use crate::syntax::{ParsedFile, RustPath};
use crate::violation::Violation;
use repository::Repository;
use syn::punctuated::Punctuated;
use syn::{Meta, Token};

const LINTS: &[&str] = &[
    "clippy::missing_docs_in_private_items",
    "clippy::missing_errors_doc",
    "clippy::missing_panics_doc",
    "clippy::pedantic",
    "clippy::restriction",
    "missing_docs",
    "rustdoc::all",
    "rustdoc::missing_crate_level_docs",
];

pub fn check_file(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for attribute in file.expanded_attributes {
        let Meta::List(list) = &attribute.meta else {
            continue;
        };
        let level = RustPath::new(&list.path).to_string();
        if !matches!(level.as_str(), "warn" | "deny" | "forbid") {
            continue;
        }
        let lints = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated);
        for lint in lints.into_iter().flatten() {
            let name = RustPath::new(lint.path()).to_string();
            if LINTS.contains(&name.as_str()) {
                violations.push(file.violation_at(attribute.span, &message(&name)));
            }
        }
    }
    violations
}

pub fn check_repository(repository: &Repository) -> Vec<Violation> {
    let mut violations = Vec::new();
    for manifest in &repository.manifests {
        for lint in manifest.lints() {
            let is_on = lint.level != Some("allow");
            if is_on && LINTS.contains(&lint.name.as_str()) {
                let line = lint.line(manifest);
                let message = message(&lint.name);
                violations.push(Violation::on_line(&manifest.file.path, line, &message));
            }
        }
    }
    violations
}

fn message(lint: &str) -> String {
    format!("`{lint}` はコメントを要求する lint です。設定を削除してください。")
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn attributes_do_not_turn_them_on() {
        let code = r"
            #![warn(missing_docs)]
            #![deny(unused, clippy::missing_errors_doc)]
            #![deny(unused)]
            #![warn(clippy::pedantic)]
        ";
        assert_eq!(sample_report::lines(code, "comment-lint"), [1, 2, 4]);
    }

    #[test]
    fn manifests_do_not_turn_them_on_either() {
        let example = r#"
            # file: Cargo.toml
            [workspace.lints.rust]
            missing_docs = "warn"
            dead_code = "warn"
            [workspace.lints.clippy]
            missing_errors_doc = { level = "deny", priority = 1 }
            missing_panics_doc = "allow"
            pedantic = "warn"
        "#;
        let places = sample_report::places(example, "comment-lint");
        assert_eq!(places, ["Cargo.toml:2", "Cargo.toml:5", "Cargo.toml:7"]);
    }
}
