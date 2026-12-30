use super::lint_scope::LintScope;
use super::{casts, lints};
use crate::definition::check::Check;
use crate::definition::generated_file::GeneratedFile;
use crate::definition::required_tool::RequiredTool;
use crate::definition::scratch_dir;
use repository::{Manifest, Repository, test_names};

pub fn list_checks(repository: &Repository) -> Vec<Check> {
    let scopes = LintScope::find_all(repository);
    scopes.iter().flat_map(list_checks_in).collect()
}

fn list_checks_in(scope: &LintScope<'_>) -> Vec<Check> {
    let mut checks = vec![all_code_check(scope)];
    checks.extend(production_check(scope));
    checks.push(casts::check(scope));
    let clippy = RequiredTool::new("clippy", "cargo clippy --version");
    let complete = |check: Check| {
        let check = check.needing_build().with_required_tool(clippy.clone());
        match scope.target {
            Some(target) => Check {
                target: Some(target.to_owned()),
                ..check
                    .with_argument("--target".to_owned())
                    .with_argument(target.to_owned())
            },
            None => check,
        }
    };
    checks.into_iter().map(complete).collect()
}

pub fn settings() -> GeneratedFile {
    GeneratedFile::new("clippy.toml", include_str!("clippy.toml"))
}

fn all_code_check(scope: &LintScope<'_>) -> Check {
    let code = scope.select_all_code();
    let target_dir = scope.dir.path_to("target");
    let command = format!("cargo clippy {code} --all-features --locked --target-dir {target_dir}");
    with_lints(lints::ALL_CODE, Check::new("lint", &scope.dir, &command))
}

fn production_check(scope: &LintScope<'_>) -> Option<Check> {
    let production = scope.production();
    if production.is_empty() {
        return None;
    }
    let code = scope.select_production();
    let features = select_features(&production);
    let target_dir = scope.dir.path_to(scratch_dir::PATH);
    let command = format!("cargo clippy {code}{features} --locked --target-dir {target_dir}");
    let check = Check::new("lint（本番コード）", &scope.dir, &command);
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
        let check = production_check(&LintScope::find_all(&repository)[0]);
        let command = check.expect("there is production code").arguments.join(" ");
        let options = command.strip_prefix("clippy --workspace");
        let options = options
            .and_then(|options| options.strip_suffix(" --locked --target-dir target/repo-check"));
        options.expect("the command is known").to_owned()
    }

    #[test]
    fn every_listed_lint_is_denied() {
        let repository = sample_repository::parse("# file: Cargo.toml\n[package]\n");
        let arguments = all_code_check(&LintScope::find_all(&repository)[0]).omitted_arguments;
        let is_denied = |lint: &&str| arguments.windows(2).any(|pair| pair == ["--deny", lint]);
        assert!(lints::ALL_CODE.iter().all(is_denied), "{arguments:?}");
    }

    #[test]
    fn checks_for_a_target_name_it_in_the_command() {
        let files = r#"
            # file: rust-toolchain.toml
            [toolchain]
            targets = ["thumbv7em-none-eabihf", "aarch64-unknown-linux-gnu"]
            # file: Cargo.toml
            [package]
            name = "a"
            # file: src/lib.rs
            #![no_std]
        "#;
        let checks = list_checks(&sample_repository::parse(files));
        let targets = checks.iter().map(|check| {
            let mut arguments = check.arguments.iter();
            arguments.find(|argument| *argument == "--target")?;
            arguments.next().map(String::as_str)
        });
        let targets: Vec<Option<&str>> = targets.collect();
        let mcu = Some("thumbv7em-none-eabihf");
        let linux = Some("aarch64-unknown-linux-gnu");
        let expected = [None, None, None, mcu, mcu, mcu, linux, linux, linux];
        assert_eq!(targets, expected);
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
        let commands = list_checks(&repository).into_iter();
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
