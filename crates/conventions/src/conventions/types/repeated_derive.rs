use crate::syntax::{ParsedFile, rust_path};
use crate::violation::Violation;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for definition in file.nodes.type_definitions() {
        let attributes = definition.attributes.iter();
        let derives = attributes.filter(|attribute| rust_path::path_is(attribute.path(), "derive"));
        for repeated in derives.skip(1) {
            let message = "`derive` が複数あります。1つにまとめてください。";
            violations.push(file.violation_at(repeated.pound_token.span, message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn a_type_has_one_derive() {
        let code = r#"
            #[derive(Clone)]
            #[repr(C)]
            #[derive(Debug)]
            struct A;
            #[derive(Clone)]
            #[cfg_attr(feature = "serde", derive(Serialize))]
            enum B {}
        "#;
        assert_eq!(sample_report::lines(code, "repeated-derive"), [3]);
    }
}
