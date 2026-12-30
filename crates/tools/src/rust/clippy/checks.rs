use super::{casts, lints};
use crate::definition::check::Check;
use crate::definition::dir_in_repository::DirInRepository;
use crate::definition::generated_file::GeneratedFile;
use crate::definition::required_tool::RequiredTool;
use crate::definition::scratch_dir;
use repository::{Manifest, Workspace, test_names};

pub fn list_checks(workspace: &Workspace<'_>) -> Vec<Check> {
    let dir = DirInRepository::of_workspace(workspace);
    let mut checks = vec![all_code_check(&dir)];
    checks.extend(production_check(workspace, &dir));
    checks.push(casts::check(&dir));
    let clippy = RequiredTool::new("clippy", "cargo clippy --version");
    let complete = |check: Check| {
        let check = check.needing_build();
        check.with_required_tool(clippy.clone())
    };
    checks.into_iter().map(complete).collect()
}

pub fn settings() -> GeneratedFile {
    GeneratedFile::new("clippy.toml", include_str!("clippy.toml"))
}

fn all_code_check(dir: &DirInRepository) -> Check {
    let command = "cargo clippy --workspace --all-targets --all-features --locked";
    let command = format!("{command} --target-dir {}", dir.path_to("target"));
    with_lints(lints::ALL_CODE, Check::new("lint", dir, &command))
}

fn production_check(workspace: &Workspace<'_>, dir: &DirInRepository) -> Option<Check> {
    let packages = workspace.packages.iter().copied();
    let (testing, production): (Vec<&Manifest>, Vec<&Manifest>) =
        packages.partition(|manifest| test_names::is_test_dir(&manifest.file.dir));
    if production.is_empty() {
        return None;
    }
    let target = dir.path_to(scratch_dir::PATH);
    let mut command = format!("cargo clippy --workspace --locked --target-dir {target}");
    let excluded = testing
        .iter()
        .filter_map(|manifest| manifest.package_name());
    for name in excluded {
        command.push_str(&format!(" --exclude {name}"));
    }
    command.push_str(&select_features(&production));
    let check = Check::new("lint（本番コード）", dir, &command);
    Some(with_lints(lints::PRODUCTION, check))
}

fn with_lints(lints: &[&str], check: Check) -> Check {
    let mut check = check.with_omitted_arguments("-- --deny warnings");
    for lint in lints {
        check = check.with_omitted_arguments(&format!("--deny {lint}"));
    }
    for lint in lints::ALLOWED {
        check = check.with_omitted_arguments(&format!("--allow {lint}"));
    }
    check
}

fn select_features(packages: &[&Manifest]) -> String {
    let mut production = Vec::new();
    let mut has_test_features = false;
    for package in packages {
        let name = package.package_name().unwrap_or_default();
        for feature in package.features() {
            if test_names::is_test_feature(feature) {
                has_test_features = true;
            } else {
                production.push(format!("{name}/{feature}"));
            }
        }
    }
    if !has_test_features {
        " --all-features".to_owned()
    } else if production.is_empty() {
        String::new()
    } else {
        format!(" --features {}", production.join(","))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    fn options(files: &str) -> String {
        let repository = sample_repository::parse(files);
        let check = production_check(&repository.workspaces()[0], &DirInRepository::root());
        let command = check.expect("there is production code").arguments.join(" ");
        let expected = "clippy --workspace --locked --target-dir target/repo-check";
        let options = command.strip_prefix(expected);
        options.expect("the command is known").to_owned()
    }

    #[test]
    fn every_listed_lint_is_denied() {
        let arguments = all_code_check(&DirInRepository::root()).omitted_arguments;
        let is_denied = |lint: &&str| arguments.windows(2).any(|pair| pair == ["--deny", lint]);
        assert!(lints::ALL_CODE.iter().all(is_denied), "{arguments:?}");
    }

    #[test]
    fn leaves_out_test_packages_and_test_features() {
        let files = r#"
            # file: Cargo.toml
            [workspace]
            members = ["a", "testing/*"]
            # file: a/Cargo.toml
            [package]
            name = "a"
            [features]
            fast = []
            slow-test = []
            # file: testing/t/Cargo.toml
            [package]
            name = "t"
            [features]
            slow = []
            # file: other/Cargo.toml
            [package]
            name = "other"
            [features]
            x = []
        "#;
        assert_eq!(options(files), " --exclude t --features a/fast");
    }

    #[test]
    fn a_workspace_only_for_tests_has_no_production_code() {
        let files = r#"
            # file: fuzz/Cargo.toml
            [package]
            name = "f"
            [workspace]
        "#;
        let repository = sample_repository::parse(files);
        let commands = list_checks(&repository.workspaces()[0]).into_iter();
        let names: Vec<&str> = commands.map(|check| check.name).collect();
        assert_eq!(names, ["lint", "整数の型変換"]);
    }

    #[test]
    fn a_package_without_a_workspace_is_checked_alone() {
        let files = r#"
            # file: Cargo.toml
            [package]
            name = "a"
            [features]
            slow-test = []
            # file: b/Cargo.toml
            [package]
            name = "b"
            [features]
            x = []
        "#;
        assert_eq!(options(files), "");
        let plain = "# file: Cargo.toml\n[package]\nname = \"a\"\n";
        assert_eq!(options(plain), " --all-features");
    }

    #[test]
    fn optional_dependencies_are_features() {
        let optional = r#"
            # file: Cargo.toml
            [package]
            name = "a"
            [features]
            slow-test = []
            full = ["dep:b"]
            [dependencies]
            a = { version = "1", optional = true }
            b = { version = "1", optional = true }
        "#;
        assert_eq!(options(optional), " --features a/full,a/a");
    }
}
