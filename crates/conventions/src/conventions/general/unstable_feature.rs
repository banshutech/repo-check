use crate::syntax::{ParsedFile, rust_path};
use crate::violation::Violation;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for attribute in file.expanded_attributes {
        if rust_path::path_is(attribute.meta.path(), "feature") {
            let message = "unstable な機能を使用しています。stable の機能に置き換えてください。";
            violations.push(file.violation_at(attribute.span, message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn conditions_do_not_hide_a_feature() {
        let code = r#"
            #![feature(never_type)]
            #![cfg_attr(nightly, feature(never_type))]
            #![cfg(feature = "std")]
        "#;
        assert_eq!(sample_report::lines(code, "unstable-feature"), [1, 2]);
    }
}
