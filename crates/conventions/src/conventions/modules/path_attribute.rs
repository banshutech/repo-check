use crate::syntax::{ParsedFile, attributes};
use crate::violation::Violation;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for module in &file.nodes.modules {
        if attributes::contains(&module.attrs, "path") {
            let message =
                "`#[path]` は禁止です。モジュールと同じ名前のファイルに移動してください。";
            violations.push(file.violation_at(module.ident.span(), message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn finds_paths_behind_conditions() {
        let code = r#"
            #[path = "a.rs"]
            mod b;
            #[cfg_attr(unix, path = "unix.rs")]
            mod c;
            mod path;
        "#;
        assert_eq!(sample_report::lines(code, "path-attribute"), [2, 4]);
    }
}
