use crate::violation::Violation;
use repository::{LineNumber, Repository, Workspace};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

struct UndeclaredUse<'text> {
    version: &'text str,
    path: &'text Path,
    line: LineNumber,
}

pub fn check(repository: &Repository) -> Vec<Violation> {
    let mut found = Vec::new();
    for Workspace { root, packages } in repository.workspaces() {
        let declared = root.workspace_dependencies();
        let mut undeclared: BTreeMap<&str, Vec<UndeclaredUse<'_>>> = BTreeMap::new();
        for member in packages {
            for dependency in member.dependencies() {
                if dependency.is_inherited() {
                    continue;
                }
                let path = &member.file.path;
                let line = dependency.line(member);
                let package = dependency.package_name;
                let key = dependency.key;
                let same = declared
                    .iter()
                    .filter(|shared| shared.package_name == package);
                if let Some(shared) = same.max_by_key(|shared| shared.key == key) {
                    let message = message_about(key, shared.key, package);
                    found.push(Violation::on_line(path, line, &message));
                } else if let Some(version) = dependency.version() {
                    let uses = undeclared.entry(package).or_default();
                    uses.push(UndeclaredUse {
                        version,
                        path,
                        line,
                    });
                }
            }
        }
        for (package, uses) in undeclared {
            found.extend(check_versions(package, &uses));
        }
    }
    found
}

fn message_about(key: &str, shared: &str, package: &str) -> String {
    if key == shared {
        format!(
            "`{key}` をワークスペースから継承していません。`{key}.workspace = true` と書いてください。"
        )
    } else {
        format!(
            "`{package}` を別の名前で使用しています。`{key}` をワークスペースに書き、継承してください。"
        )
    }
}

fn check_versions(package: &str, uses: &[UndeclaredUse<'_>]) -> Vec<Violation> {
    let mut versions: BTreeMap<&Path, BTreeSet<&str>> = BTreeMap::new();
    for used in uses {
        versions.entry(used.path).or_default().insert(used.version);
    }
    let versions: BTreeSet<BTreeSet<&str>> = versions.into_values().collect();
    if versions.len() < 2 {
        return Vec::new();
    }
    let message = format!(
        "`{package}` のバージョンがパッケージごとに違います。`[workspace.dependencies]` にまとめてください。"
    );
    uses.iter()
        .map(|used| Violation::on_line(used.path, used.line, &message))
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn reports_versions_that_differ_or_that_the_workspace_declares() {
        let example = r#"
            # file: Cargo.toml
            [workspace]
            members = ["*"]
            [workspace.dependencies]
            log = "1"
            # file: a/Cargo.toml
            [package]
            name = "a"
            [dependencies]
            log = "1"
            serde = "1"
            syn = "2"
            # file: b/Cargo.toml
            [package]
            name = "b"
            [dependencies]
            log.workspace = true
            serde = "1.1"
            syn = "2"
            rand = "0.8"
            new-rand = { package = "rand", version = "0.9" }
        "#;
        assert_eq!(
            sample_report::places(example, "unshared-dependency"),
            ["a/Cargo.toml:4", "a/Cargo.toml:5", "b/Cargo.toml:5"]
        );
    }

    #[test]
    fn a_renamed_dependency_is_compared_by_its_package() {
        let example = r#"
            # file: Cargo.toml
            [workspace]
            members = ["a"]
            [workspace.dependencies]
            serde = "1"
            log = "1"
            # file: a/Cargo.toml
            [package]
            name = "a"
            [dependencies]
            s = { package = "serde", version = "1.1" }
            log = { package = "my-log", version = "1" }
        "#;
        assert_eq!(
            sample_report::places(example, "unshared-dependency"),
            ["a/Cargo.toml:4"]
        );
        let message = &sample_report::messages(example, "unshared-dependency")[0];
        assert!(message.contains("`s` をワークスペースに書き"), "{message}");
    }

    #[test]
    fn a_dependency_with_the_same_name_is_inherited() {
        let example = r#"
            # file: Cargo.toml
            [workspace]
            members = ["a"]
            [workspace.dependencies]
            old-rand = { package = "rand", version = "0.8" }
            rand = "0.9"
            # file: a/Cargo.toml
            [package]
            name = "a"
            [dependencies]
            old-rand = { package = "rand", version = "0.8" }
        "#;
        let message = &sample_report::messages(example, "unshared-dependency")[0];
        assert!(message.contains("`old-rand.workspace = true`"), "{message}");
    }
}
