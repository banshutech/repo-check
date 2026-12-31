use crate::definition::check::Check;
use crate::{github_actions, gitleaks, markdown, python, rust, typescript};
use repository::Repository;

pub fn list_checks(repository: &Repository) -> Vec<Check> {
    let mut checks = rust::checks::list_format_checks(repository);
    checks.push(gitleaks::check());
    checks.extend(markdown::rumdl::check(repository));
    checks.extend(github_actions::check(repository));
    checks.extend(python::checks::list_checks(repository));
    checks.extend(typescript::checks::list_checks(repository));
    checks.extend(rust::checks::list_checks(repository));
    checks
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;
    use std::path::Path;

    #[test]
    fn checks_every_workspace_and_tests_the_root() {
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
        assert_eq!(dirs("lint"), ["", "b", "c/fuzz"].map(Path::new));
        assert_eq!(dirs("整数の型変換"), ["", "b", "c/fuzz"].map(Path::new));
        assert_eq!(dirs("lint（本番コード）"), ["", "b"].map(Path::new));
        assert_eq!(dirs("テスト"), [""].map(Path::new));
    }

    #[test]
    fn the_extra_checks_run_last_and_only_from_the_root_workspace() {
        let last = |files: &str| -> String {
            let checks = list_checks(&sample_repository::parse(files));
            let last = checks.last().expect("a Rust repository has checks");
            last.shown_command()
        };
        let member = r#"
            # file: Cargo.toml
            [workspace]
            members = ["extra-repo-check"]
            # file: extra-repo-check/Cargo.toml
            [package]
            name = "extra-repo-check"
        "#;
        let extra = "cargo run --package extra-repo-check --all-features --locked";
        assert_eq!(last(member), extra);
        let excluded = member.replace("members", "exclude");
        assert_ne!(last(&excluded), extra);
    }

    #[test]
    fn programs_run_only_when_there_is_something_to_check() {
        let programs = |path: &str| -> Vec<String> {
            let checks = list_checks(&sample_repository::with_files(&[path])).into_iter();
            let mut programs: Vec<String> = checks.map(|check| check.program).collect();
            programs.retain(|program| program != "gitleaks");
            programs.dedup();
            programs
        };
        assert_eq!(programs("README.md"), ["rumdl"]);
        assert_eq!(programs(".github/workflows/README.md"), ["rumdl"]);
        assert_eq!(programs(".github/workflows/ci.yml"), ["actionlint"]);
        assert_eq!(programs("scripts/pyproject.toml"), [""; 0]);
        assert_eq!(programs("a.ts"), [""; 0]);
        assert_eq!(programs("src/lib.rs"), ["cargo"]);
        assert_eq!(programs("a/Cargo.toml"), ["cargo"]);
    }

    #[test]
    fn the_required_tools_are_known() {
        let files = r#"
            # file: Cargo.toml
            [package]
            name = "a"
            # file: .github/workflows/ci.yml
            # file: pyproject.toml
            # file: a.py
            # file: bun.lock
            # file: tsconfig.json
            # file: a.ts
            # file: README.md
        "#;
        let checks = list_checks(&sample_repository::parse(files));
        let tools = checks.iter().flat_map(|check| &check.required_tools);
        let mut names: Vec<&str> = tools.map(|tool| tool.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        let expected = [
            "actionlint",
            "basedpyright（pyproject.toml の依存）",
            "bun",
            "cargo",
            "cargo-deny",
            "cargo-machete",
            "clippy",
            "gitleaks",
            "oxfmt（package.json の依存）",
            "oxlint（package.json の依存）",
            "pytest（pyproject.toml の依存）",
            "ruff（pyproject.toml の依存）",
            "rumdl",
            "rustfmt",
            "shellcheck",
            "tsc（package.json の依存）",
            "uv",
        ];
        assert_eq!(names, expected);
    }
}
