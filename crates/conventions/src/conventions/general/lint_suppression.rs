use crate::syntax::{ParsedFile, RustPath, attributes, cfg, rust_path};
use crate::violation::Violation;
use proc_macro2::TokenTree;
use std::slice;
use syn::Meta;
use syn::spanned::Spanned;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for attribute in file.expanded_attributes {
        let name = RustPath::new(attribute.meta.path()).to_string();
        let lifts_a_lint = name == "allow" || name == "expect";
        let loosens_clippy = name == "clippy::cognitive_complexity" || name == "clippy::msrv";
        let skips_rustfmt = name.starts_with("rustfmt");
        if cancels_deny_warnings(&attribute.meta) {
            let message = "`warn(warnings)` は禁止です。削除してください。";
            violations.push(file.violation_at(attribute.span, message));
        } else if lifts_a_lint || loosens_clippy || skips_rustfmt {
            let message =
                format!("`#[{name}]` による検査の無効化は禁止です。コードを修正してください。");
            violations.push(file.violation_at(attribute.span, &message));
        }
    }
    for attribute in &file.nodes.attributes {
        if attributes::contains(slice::from_ref(*attribute), "automatically_derived") {
            let message = "`#[automatically_derived]` は禁止です。削除してください。";
            violations.push(file.violation_at(attribute.span(), message));
        }
    }
    for condition in cfg::find_conditions(file.tokens.clone()) {
        for part in condition.self_and_nested() {
            if part.text == "clippy" {
                let message = "`cfg(clippy)` は禁止です。条件を削除してください。";
                violations.push(file.violation_at(part.span, message));
            }
        }
    }
    violations
}

fn cancels_deny_warnings(meta: &Meta) -> bool {
    let is_warnings =
        |token: TokenTree| matches!(token, TokenTree::Ident(name) if name == "warnings");
    matches!(meta, Meta::List(list) if rust_path::path_is(&list.path, "warn")
        && list.tokens.clone().into_iter().any(is_warnings))
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn reports_every_way_to_turn_a_check_off() {
        let code = r#"
            #![allow(unused)]
            #[cfg_attr(test, allow(unused))]
            fn a() {}
            #[expect(dead_code, reason = "x")]
            fn b() {}
            #[allow(unused)]
            fn c() {}
            #[deny(unused)]
            fn d() {}
            #[rustfmt::skip]
            fn e() {}
            #[clippy::cognitive_complexity = "100"]
            fn f() {}
            #[automatically_derived]
            impl A for B {}
            #[cfg_attr(all(), automatically_derived)]
            impl A for C {}
            #[clippy::msrv = "1.50"]
            fn g() {}
        "#;
        assert_eq!(
            sample_report::lines(code, "lint-suppression"),
            [1, 2, 4, 6, 10, 12, 14, 16, 18]
        );
    }

    #[test]
    fn attributes_that_add_checks_are_allowed() {
        let code = r"
            #[clippy::format_args]
            macro_rules! show { () => {}; }
            #[clippy::has_significant_drop]
            struct Guard;
        ";
        assert_eq!(sample_report::lines(code, "lint-suppression"), [0; 0]);
    }

    #[test]
    fn generated_code_may_only_say_that_it_is_derived() {
        let code = r"
            fn a() { quote! { #[automatically_derived] impl A for B {} } }
            fn b() { quote! { #[allow(unused)] impl A for B {} } }
        ";
        assert_eq!(sample_report::lines(code, "lint-suppression"), [2]);
    }

    #[test]
    fn looks_inside_macros() {
        let code = r#"
            macro_rules! m {
                () => {
                    #[allow(unused)]
                    fn a() {}
                };
            }
            fn allow() { x![allow(unused)]; y!(#, [allow(unused)]) }
        "#;
        assert_eq!(sample_report::lines(code, "lint-suppression"), [3]);
    }

    #[test]
    fn reports_warn_warnings_and_skipped_macros() {
        let code = r#"
            #![warn(warnings, clippy::unwrap_used)]
            #![warn(missing_docs)]
            #[rustfmt::skip::macros(vec)]
            fn a() {}
        "#;
        assert_eq!(sample_report::lines(code, "lint-suppression"), [1, 3]);
        let message = &sample_report::messages(code, "lint-suppression")[0];
        assert!(message.contains("`warn(warnings)`"), "{message}");
    }

    #[test]
    fn a_condition_of_cfg_attr_may_be_anything() {
        let code = r#"
            #[cfg_attr(true, allow(dead_code))]
            fn a() {}
            macro_rules! m {
            ($c:meta) => {
            #[cfg_attr($c, allow(dead_code))]
            fn b() {}
            };
            }
        "#;
        assert_eq!(sample_report::lines(code, "lint-suppression"), [1, 5]);
    }

    #[test]
    fn reports_code_hidden_from_clippy() {
        let code = r#"
            #[cfg(not(clippy))]
            fn a() {}
            #[cfg_attr(clippy, x)]
            fn b() {}
            #[cfg(feature = "clippy")]
            fn c() {}
        "#;
        assert_eq!(sample_report::lines(code, "lint-suppression"), [1, 3]);
    }

    #[test]
    fn reports_the_older_way_to_skip_rustfmt() {
        let code = r"
            #[cfg_attr(any(), rustfmt_skip)]
            fn a() {}
        ";
        assert_eq!(sample_report::lines(code, "lint-suppression"), [1]);
    }
}
