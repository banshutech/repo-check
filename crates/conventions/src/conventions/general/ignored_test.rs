use crate::syntax::{ParsedFile, rust_path};
use crate::violation::Violation;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for attribute in file.expanded_attributes {
        if rust_path::path_is(attribute.meta.path(), "ignore") {
            let message = "テストが無効になっています。修正するか削除してください。";
            violations.push(file.violation_at(attribute.span, message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn finds_ignore_inside_cfg_attr() {
        let code = r#"
            #[test]
            #[cfg_attr(miri, ignore)]
            fn a() {}
            #[test]
            #[ignore = "slow"]
            fn b() {}
        "#;
        assert_eq!(sample_report::lines(code, "ignored-test"), [2, 5]);
    }

    #[test]
    fn looks_inside_macros() {
        let code = r#"
            proptest! {
                #[test]
                #[ignore]
                fn a(x in 0..1) {}
            }
        "#;
        assert_eq!(sample_report::lines(code, "ignored-test"), [3]);
    }
}
