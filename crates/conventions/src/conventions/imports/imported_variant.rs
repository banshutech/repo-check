use crate::syntax::{ParsedFile, imports};
use crate::violation::Violation;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for item in &file.nodes.uses {
        let imports = imports::list(&item.tree);
        if imports
            .iter()
            .any(|import| imports::is_variant(&import.path))
        {
            let message =
                "enum のバリアントをインポートしています。`型::バリアント` と書いてください。";
            violations.push(file.violation_at(imports::start_span(item), message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn variants_are_written_with_their_enum() {
        let code = r"
            use Color::Red;
            use std::cmp::Ordering::{Equal, Less};
            use std::cmp::Ordering;
            use serde_json::Value::Null;
            use windows::Foundation::Uri;
            use crate::OS::Linux;
            fn f() {
                use Color::Red;
            }
        ";
        assert_eq!(
            sample_report::lines(code, "imported-variant"),
            [1, 2, 4, 6, 8]
        );
    }
}
