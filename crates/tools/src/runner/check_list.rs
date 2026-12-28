use crate::definition::check::Check;
use crate::{gitleaks, rust};
use repository::Repository;

pub fn list_checks(repository: &Repository) -> Vec<Check> {
    let mut checks = rust::checks::list_checks(repository);
    checks.push(gitleaks::check());
    checks
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;
    use std::path::Path;

    #[test]
    fn checks_every_workspace() {
        let files = r#"
            # file: Cargo.toml
            [workspace]
            members = ["a"]
            exclude = ["b", "c"]
            # file: a/Cargo.toml
            [package]
            name = "a"
            # file: b/Cargo.toml
            [package]
            name = "b"
            # file: c/fuzz/Cargo.toml
            [package]
            name = "f"
            [workspace]
        "#;
        let checks = list_checks(&sample_repository::parse(files));
        let dirs = |name: &str| -> Vec<&Path> {
            let checks = checks.iter().filter(|check| check.name == name);
            checks.map(|check| check.dir.as_path()).collect()
        };
        assert_eq!(dirs("整形"), ["", "b", "c/fuzz"].map(Path::new));
    }
}
