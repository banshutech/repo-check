use crate::syntax::{ParsedFile, attributes, imports};
use crate::violation::Violation;
use syn::spanned::Spanned;
use syn::{Item, ItemFn, ItemMod, Meta};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for list in file.item_lists() {
        let is_root = file.place.is_crate_root && list.is_whole_file;
        let is_child =
            |item: &Item| matches!(item, Item::Mod(module) if !may_be_inline(file, module));
        if !list.items.iter().any(is_child) {
            continue;
        }
        let has_entry = is_root && list.items.iter().any(is_entry);
        for item in list.items {
            let is_allowed = if let Item::Mod(module) = item {
                module.content.is_none() || may_be_inline(file, module)
            } else if let Item::Use(item) = item {
                has_entry || imports::is_re_export(item)
            } else {
                is_root && belongs_to_a_root(item)
            };
            if !is_allowed && !file.is_test_code(item.span()) {
                let message = if matches!(item, Item::Mod(_)) {
                    "モジュールの中身が `mod` の `{}` の中にあります。別のファイルに移動してください。"
                } else {
                    "子モジュールを持つモジュールにコードがあります。子モジュールに移動してください。"
                };
                violations.push(file.violation_at(item.span(), message));
            }
        }
    }
    violations
}

fn may_be_inline(file: &ParsedFile<'_>, module: &ItemMod) -> bool {
    let is_binding = module.content.is_some() && attributes::has_third_party(&module.attrs);
    file.is_test_code(module.mod_token.span) || is_binding
}

fn belongs_to_a_root(item: &Item) -> bool {
    let is_macro_call = matches!(item, Item::Macro(item) if item.ident.is_none());
    is_macro_call || matches!(item, Item::ExternCrate(_)) || is_entry(item)
}

fn is_entry(item: &Item) -> bool {
    matches!(item, Item::Fn(function) if function.sig.ident == "main" || is_proc_macro(function))
}

fn is_proc_macro(function: &ItemFn) -> bool {
    let metas = attributes::expand(&function.attrs);
    metas.iter().any(|meta: &Meta| {
        let name = meta.path().get_ident().map(ToString::to_string);
        name.is_some_and(|name| name.starts_with("proc_macro"))
    })
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    const ID: &str = "code-in-parent-module";

    #[test]
    fn a_parent_holds_declarations_and_re_exports() {
        let example = r"
            // file: src/lib.rs
            extern crate alloc;
            use std::fmt;
            pub use a::A;
            mod a;
            #[cfg(unix)]
            mod b;
            const X: u8 = 1;
            #[cxx::bridge]
            mod ffi { fn f() {} }
            #[cfg_attr(unix, cxx::bridge)]
            mod unix_ffi { fn f() {} }
            #[cfg(test)]
            mod tests { fn g() {} }
            // file: src/a.rs
            pub struct A;
            #[cfg(test)]
            mod tests;
            // file: src/c.rs
            extern crate core;
            #[rustfmt::skip]
            mod inner { fn f() {} }
        ";
        assert_eq!(
            sample_report::places(example, ID),
            ["src/c.rs:1", "src/c.rs:2", "src/lib.rs:2", "src/lib.rs:7"]
        );
        let message = &sample_report::messages(example, ID)[1];
        assert!(message.contains("別のファイル"), "{message}");
    }

    #[test]
    fn a_binary_root_holds_main_and_what_it_imports() {
        let example = r"
            // file: src/main.rs
            use std::process::ExitCode;
            mod app;
            fn main() -> ExitCode { app::run() }
            fn helper() {}
            // file: tests/api.rs
            mod common;
            #[test]
            fn works() {}
        ";
        assert_eq!(sample_report::places(example, ID), ["src/main.rs:4"]);
    }

    #[test]
    fn a_module_declared_for_tests_is_not_checked() {
        let example = r"
            // file: src/lib.rs
            #[cfg(test)]
            mod fixtures;
            // file: src/fixtures.rs
            mod server;
            pub fn start() {}
        ";
        assert_eq!(sample_report::places(example, ID), [""; 0]);
    }

    #[test]
    fn a_macro_call_is_code_outside_the_crate_root() {
        let example = r"
            // file: src/lib.rs
            mod a;
            uniffi::setup_scaffolding!();
            macro_rules! own { () => {} }
            #[proc_macro_derive(A)]
            pub fn derive(input: TokenStream) -> TokenStream { a::derive(input) }
            // file: src/a.rs
            mod b;
            pin_project! { pub struct X { y: u8 } }
        ";
        let expected = ["src/a.rs:2", "src/lib.rs:3"];
        assert_eq!(sample_report::places(example, ID), expected);
    }
}
