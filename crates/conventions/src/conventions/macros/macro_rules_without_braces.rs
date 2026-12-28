use crate::syntax::ParsedFile;
use crate::violation::Violation;
use syn::MacroDelimiter;
use syn::spanned::Spanned;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for item in &file.nodes.macro_items {
        let has_braces = matches!(item.mac.delimiter, MacroDelimiter::Brace(_));
        if item.ident.is_some() && !has_braces {
            let message = "`macro_rules!` が波括弧で囲まれていません。`macro_rules! 名前 { ... }` と書いてください。";
            violations.push(file.violation_at(item.mac.path.span(), message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn only_definitions_need_braces() {
        let code = r"
            macro_rules! a [ () => {}; ];
            macro_rules! b { () => {}; }
            describe!(b);
        ";
        assert_eq!(
            sample_report::lines(code, "macro-rules-without-braces"),
            [1]
        );
    }
}
