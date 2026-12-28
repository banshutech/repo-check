use crate::syntax::{ParsedFile, attributes};
use crate::violation::Violation;

const LAZY: &[&str] = &["Future", "Iterator", "Stream"];

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let nodes = &file.nodes;
    let mut violations = Vec::new();
    for definition in nodes.type_definitions() {
        let is_lazy = LAZY
            .iter()
            .any(|name| file.implements(definition.name, name));
        let acts_on_drop = file.implements(definition.name, "Drop");
        if is_lazy && !acts_on_drop && !attributes::contains(definition.attributes, "must_use") {
            let name = definition.name;
            let message = format!("`{name}` に `#[must_use]` がありません。追加してください。");
            violations.push(file.violation_at(name.span(), &message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn lazy_types_do_nothing_until_they_are_used() {
        let code = r#"
            struct A;
            impl Iterator for A { type Item = u8; }
            #[must_use = "iterators are lazy"]
            struct B;
            impl Iterator for B { type Item = u8; }
            struct Drain;
            impl Iterator for Drain { type Item = u8; }
            impl Drop for Drain { fn drop(&mut self) {} }
            struct Sleep;
            impl Future for Sleep { type Output = (); }
            struct Lines;
            impl Stream for Lines { type Item = u8; }
        "#;
        assert_eq!(sample_report::lines(code, "missing-must-use"), [1, 9, 11]);
    }

    #[test]
    fn a_type_with_the_same_name_in_another_file_is_another_type() {
        let files = r"
            // file: src/lib.rs
            mod table;
            mod text;
            // file: src/text.rs
            #[must_use]
            pub struct Rows;
            impl Iterator for Rows { type Item = u8; }
            // file: src/table.rs
            pub struct Rows { pub count: usize }
        ";
        assert_eq!(sample_report::places(files, "missing-must-use"), [""; 0]);
    }
}
