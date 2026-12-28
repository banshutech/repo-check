use crate::syntax::{ParsedFile, RustPath, rust_path, tokens};
use crate::violation::Violation;
use quote::ToTokens;
use syn::spanned::Spanned;

const AUTOMATIC_SECTIONS: &[&str] = &[
    ".CRT$XC",
    ".CRT$XI",
    ".CRT$XP",
    ".CRT$XT",
    ".ctors",
    ".dtors",
    ".fini_array",
    ".init_array",
    ".preinit_array",
    "__mod_init_func",
    "__mod_term_func",
];

const MESSAGE: &str = "`main` の前後に自動で実行されるコードです。`main` から呼び出してください。";

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for attribute in file.expanded_attributes {
        let path = attribute.meta.path();
        let is_hook =
            rust_path::last_name_is(path, "ctor") || rust_path::last_name_is(path, "dtor");
        let literals = tokens::literals(attribute.meta.to_token_stream());
        let mut texts = literals.iter().map(ToString::to_string);
        let is_automatic = |text: String| {
            AUTOMATIC_SECTIONS
                .iter()
                .any(|section| text.contains(section))
        };
        let is_section = tokens::count_ident(&attribute.meta, "link_section") > 0;
        if is_hook || (is_section && texts.any(is_automatic)) {
            violations.push(file.violation_at(attribute.span, MESSAGE));
        }
    }
    for call in &file.nodes.macro_calls {
        if RustPath::new(&call.path).is("inventory::submit") {
            violations.push(file.violation_at(call.path.span(), MESSAGE));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn nothing_runs_before_or_after_main() {
        let code = r#"
            #[ctor::ctor]
            fn a() {}
            #[unsafe(link_section = ".init_array")]
            static B: fn() = a;
            #[cfg_attr(windows, link_section = ".CRT$XCU")]
            static C: fn() = a;
            #[unsafe(link_section = ".data")]
            static D: u8 = 1;
            inventory::submit! { D }
            #[unsafe(link_section = ".fini_array")]
            static E: fn() = a;
        "#;
        assert_eq!(
            sample_report::lines(code, "code-before-main"),
            [1, 3, 5, 9, 10]
        );
    }
}
