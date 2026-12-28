use crate::syntax::{ParsedFile, RustPath, attributes, error_types};
use crate::violation::Violation;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let error_names = names_of_the_error_derive(file);
    let mut violations = Vec::new();
    for definition in file.nodes.type_definitions() {
        if !error_types::is_error_type(file, &definition) {
            continue;
        }
        let name = definition.name;
        if !file.implements(definition.name, "Debug") {
            let message = format!("`{name}` が `Debug` を実装していません。derive してください。");
            violations.push(file.violation_at(name.span(), &message));
        }
        let derives = attributes::derived_traits(definition.attributes);
        let mut derives = derives.iter().map(RustPath::new);
        if !derives.any(|derive| error_names.contains(&derive.to_string())) {
            let message = format!(
                "`{name}` が `thiserror::Error` を derive していません。追加してください。"
            );
            violations.push(file.violation_at(name.span(), &message));
        }
    }
    violations
}

fn names_of_the_error_derive(file: &ParsedFile<'_>) -> Vec<String> {
    let mut names = vec!["thiserror::Error".to_owned()];
    for import in file.nodes.imports() {
        if import.path.is("thiserror::Error") {
            names.extend(import.name);
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn a_hand_written_debug_is_fine() {
        let code = r#"
            #[derive(thiserror::Error)]
            #[error("bad")]
            pub struct KeyError;
            impl std::fmt::Debug for KeyError {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("KeyError") }
            }
        "#;
        assert_eq!(sample_report::lines(code, "missing-error-derive"), [0; 0]);
    }

    #[test]
    fn sees_derives_under_cfg_attr() {
        let code = r#"
            #[cfg_attr(feature = "std", derive(Debug, thiserror::Error))]
            pub struct ReadError;
            #[cfg_attr(feature = "std", derive(Clone), cfg_attr(test, derive(thiserror::Error)))]
            pub struct WriteError;
        "#;
        assert_eq!(sample_report::lines(code, "missing-error-derive"), [4]);
    }

    #[test]
    fn skips_test_code() {
        let code = r#"
            #[cfg(test)]
            mod tests {
                pub struct FakeError;
            }
            #[cfg(test)]
            pub struct MockError;
        "#;
        assert_eq!(sample_report::lines(code, "missing-error-derive"), [0; 0]);
    }

    #[test]
    fn only_the_derive_of_thiserror_counts() {
        let code = r#"
            #[derive(Clone)]
            pub struct ReadError;
            #[derive(Debug, Clone, Copy, thiserror::Error)]
            pub enum KindError { A }
            #[derive(Debug, other::Error)]
            pub struct OtherError;
            pub struct Error;
            #[derive(Debug, derive_more::Error)]
            pub struct MoreError;
            #[derive(Debug, Error)]
            pub struct GuessedError;
            #[derive(Debug, serde::Serialize)]
            pub struct WireError { code: i32 }
        "#;
        assert_eq!(
            sample_report::lines(code, "missing-error-derive"),
            [2, 2, 6, 7, 7, 9, 11, 13]
        );
    }

    #[test]
    fn an_error_derive_imported_from_elsewhere_does_not_count() {
        let code = r"
            use derive_more::Error;
            #[derive(Debug, Error)]
            pub struct AError;
        ";
        assert_eq!(sample_report::lines(code, "missing-error-derive"), [3]);
    }

    #[test]
    fn the_derive_may_have_another_name() {
        let code = r#"
            use thiserror::Error as ThisError;
            #[derive(Debug, ThisError)]
            pub struct AError;
            #[derive(Debug, ::thiserror::Error)]
            pub struct BError;
        "#;
        assert_eq!(sample_report::lines(code, "missing-error-derive"), [0; 0]);
    }
}
