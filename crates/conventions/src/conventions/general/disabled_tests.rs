use crate::sources::SourceIndex;
use crate::violation::Violation;
use repository::{Repository, TargetKind, TargetTable};
use toml::Value;

const MESSAGE: &str = "テストが無効になっています。この設定を削除してください。";

pub fn check(repository: &Repository, index: &SourceIndex<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for manifest in &repository.manifests {
        let mut report = |line| {
            violations.push(Violation::on_line(&manifest.file.path, line, MESSAGE));
        };
        for target in repository.cargo_targets(manifest) {
            if let Some(table) = &target.table
                && is_tested(target.kind)
                && is_off(table)
                && index.has_tests(&target.root)
            {
                report(table.line(manifest, "test"));
            }
        }
        for target in repository.unlisted_targets(manifest) {
            if is_tested(target.kind)
                && index.has_tests(&target.root)
                && !index.is_in_a_target(&target.root)
            {
                report(manifest.file.line_of(&["package", target.hidden_by]));
            }
        }
    }
    violations
}

fn is_tested(kind: TargetKind) -> bool {
    matches!(
        kind,
        TargetKind::Library | TargetKind::Binary | TargetKind::Test
    )
}

fn is_off(target: &TargetTable<'_>) -> bool {
    target.table.get("test").and_then(Value::as_bool) == Some(false)
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn settings_must_not_hide_existing_tests() {
        let files = r#"
            # file: a/Cargo.toml
            [package]
            name = "a"
            autotests = false
            [lib]
            test = false
            [[bin]]
            name = "a"
            test = false
            # file: a/src/lib.rs
            #[test]
            fn f() {}
            # file: a/tests/api.rs
            #[test]
            fn g() {}
            # file: b/Cargo.toml
            [package]
            name = "b"
            autotests = false
            [[bin]]
            name = "b"
            test = false
            # file: b/src/main.rs
            fn main() {}
        "#;
        let found = sample_report::places(files, "disabled-tests");
        assert_eq!(found, ["a/Cargo.toml:3", "a/Cargo.toml:5"]);
    }

    #[test]
    fn every_target_is_compared_with_its_own_file() {
        let files = r#"
            # file: a/Cargo.toml
            [package]
            name = "a"
            [lib]
            test = false
            [[bin]]
            name = "a"
            test = false
            [[test]]
            name = "api"
            test = false
            # file: a/src/lib.rs
            # file: a/src/main.rs
            #[tokio::test]
            async fn f() {}
            # file: a/tests/api.rs
            #[test]
            fn g() {}
            # file: b/Cargo.toml
            [package]
            name = "b"
            [lib]
            path = "lib/root.rs"
            test = false
            # file: b/lib/root.rs
            #[test]
            fn f() {}
        "#;
        let found = sample_report::places(files, "disabled-tests");
        assert_eq!(
            found,
            ["a/Cargo.toml:7", "a/Cargo.toml:10", "b/Cargo.toml:5"]
        );
    }

    #[test]
    fn listed_tests_may_hold_the_other_files() {
        let files = r#"
            # file: a/Cargo.toml
            [package]
            name = "a"
            autotests = false
            [[test]]
            name = "all"
            # file: a/tests/all.rs
            mod part;
            # file: a/tests/part.rs
            #[test]
            fn f() {}
            # file: b/Cargo.toml
            [package]
            name = "b"
            autotests = false
            [[test]]
            name = "all"
            # file: b/tests/all.rs
            # file: b/tests/forgotten.rs
            #[test]
            fn f() {}
        "#;
        let found = sample_report::places(files, "disabled-tests");
        assert_eq!(found, ["b/Cargo.toml:3"]);
    }

    #[test]
    fn a_module_belongs_to_the_target_that_declares_it() {
        let files = r#"
            # file: a/Cargo.toml
            [package]
            name = "a"
            [lib]
            test = false
            [[bin]]
            name = "a"
            test = false
            # file: a/src/lib.rs
            # file: a/src/main.rs
            mod args;
            # file: a/src/args.rs
            #[test]
            fn f() {}
            # file: b/Cargo.toml
            [package]
            name = "b"
            [lib]
            path = "lib.rs"
            test = false
            # file: b/lib.rs
            # file: b/tests/api.rs
            #[test]
            fn f() {}
        "#;
        let found = sample_report::places(files, "disabled-tests");
        assert_eq!(found, ["a/Cargo.toml:7"]);
    }

    #[test]
    fn binaries_are_found_in_their_directory() {
        let files = r#"
            # file: Cargo.toml
            [package]
            name = "a"
            [[bin]]
            name = "one"
            test = false
            [[bin]]
            name = "two"
            test = false
            [[bin]]
            name = "three"
            test = false
            # file: src/bin/one.rs
            #[test]
            fn f() {}
            # file: src/bin/two/main.rs
            mod part;
            # file: src/bin/two/part.rs
            #[test]
            fn f() {}
            # file: src/bin/three.rs
            fn main() {}
        "#;
        let found = sample_report::places(files, "disabled-tests");
        assert_eq!(found, ["Cargo.toml:5", "Cargo.toml:8"]);
    }

    #[test]
    fn a_target_with_its_own_path_may_have_modules() {
        let files = r#"
            # file: Cargo.toml
            [package]
            name = "a"
            [lib]
            test = false
            [[bin]]
            name = "tool"
            path = "src/tool.rs"
            test = false
            # file: src/lib.rs
            # file: src/tool.rs
            mod part;
            # file: src/part.rs
            #[rstest]
            fn f() {}
        "#;
        let found = sample_report::places(files, "disabled-tests");
        assert_eq!(found, ["Cargo.toml:8"]);
    }

    #[test]
    fn cargo_does_not_test_examples_and_benches() {
        let files = r#"
            # file: Cargo.toml
            [package]
            name = "a"
            autobenches = false
            autoexamples = false
            # file: benches/speed.rs
            #[test]
            fn f() {}
            # file: examples/demo.rs
            #[test]
            fn f() {}
        "#;
        let found = sample_report::places(files, "disabled-tests");
        assert_eq!(found, [""; 0]);
    }

    #[test]
    fn a_binary_that_cargo_does_not_find_is_not_tested() {
        let files = r#"
            # file: Cargo.toml
            [package]
            name = "a"
            autobins = false
            # file: src/main.rs
            fn main() {}
            # file: src/bin/other.rs
            #[test]
            fn f() {}
        "#;
        let found = sample_report::places(files, "disabled-tests");
        assert_eq!(found, ["Cargo.toml:3"]);
    }

    #[test]
    fn a_library_that_cargo_does_not_find_is_not_tested() {
        let files = r#"
            # file: Cargo.toml
            [package]
            name = "a"
            autolib = false
            # file: src/main.rs
            fn main() {}
            # file: src/lib.rs
            #[test]
            fn f() {}
        "#;
        let found = sample_report::places(files, "disabled-tests");
        assert_eq!(found, ["Cargo.toml:3"]);
    }
}
