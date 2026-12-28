use crate::syntax::{ParsedFile, tokens};
use crate::violation::Violation;
use syn::AttrStyle;
use syn::spanned::Spanned;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let at_top = file.ast.attrs.len();
    let attributes = file.nodes.attributes.iter().skip(at_top);
    let mut violations = Vec::new();
    for attribute in attributes {
        let is_inner = matches!(attribute.style, AttrStyle::Inner(_));
        if is_inner && !tokens::is_doc_comment(attribute.pound_token.span) {
            let message =
                "アイテムの内側に属性があります。`#[...]` の形でアイテムの前に書いてください。";
            violations.push(file.violation_at(attribute.span(), message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn only_the_top_of_a_file_may_have_inner_attributes() {
        let code = r"
            #![no_std]
            #[cfg(unix)]
            mod a {
                //! A comment.
                #![doc(hidden)]
                fn f() {
                    #![inline]
                }
            }
        ";
        assert_eq!(sample_report::lines(code, "inner-attribute"), [5, 7]);
    }
}
