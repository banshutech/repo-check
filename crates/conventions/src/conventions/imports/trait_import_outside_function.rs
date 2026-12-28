use crate::method_traits;
use crate::syntax::{ParsedFile, imports, tokens};
use crate::violation::Violation;
use proc_macro2::{Ident, TokenStream};
use quote::ToTokens;
use syn::{Item, ItemUse};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for list in file.item_lists() {
        for item in list.items {
            if let Item::Use(item) = item
                && !imports::is_re_export(item)
            {
                for name in traits_for_one_function(file, item) {
                    let message = format!(
                        "トレイト `{name}` を使用する関数は1つだけです。`use` をその関数の中に移動してください。"
                    );
                    violations.push(file.violation_at(imports::start_span(item), &message));
                }
            }
        }
    }
    violations
}

fn traits_for_one_function(file: &ParsedFile<'_>, item: &ItemUse) -> Vec<String> {
    let mut found = Vec::new();
    for import in imports::list(&item.tree) {
        let Some(name) = import.name else {
            continue;
        };
        let is_written_once = |name: &str| name == "_" || tokens::count_ident(&file.ast, name) == 1;
        let original = import.path.last();
        if let Some(methods) = method_traits::methods_of(&import.path)
            && is_written_once(original)
            && is_written_once(&name)
            && has_one_user(file, methods)
        {
            found.push(original.to_owned());
        }
    }
    found
}

fn has_one_user(file: &ParsedFile<'_>, methods: &[&str]) -> bool {
    let uses = |tokens: TokenStream| {
        let names = tokens::idents(tokens).into_iter();
        let is_method = |name: &Ident| methods.iter().any(|method| name == method);
        names.filter(is_method).count()
    };
    let all = uses(file.tokens.clone());
    let functions = file.nodes.functions();
    let mut bodies = functions.iter().filter_map(|function| function.body);
    all > 0 && bodies.any(|body| uses(body.to_token_stream()) == all)
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    const ID: &str = "trait-import-outside-function";

    #[test]
    fn a_trait_for_one_function_is_imported_there() {
        let one = "use std::str::FromStr;\nfn f() { u8::from_str(\"1\"); }\n";
        assert_eq!(sample_report::lines(one, ID), [1]);
        let write = "use std::fmt::Write as _;\nfn f(s: String) { write!(s, \"1\"); }\n";
        assert_eq!(sample_report::lines(write, ID), [1]);
    }

    #[test]
    fn each_imported_trait_is_checked_alone() {
        let code = r"
            use std::io::{BufRead, Read};
            use anyhow::{Context, Result};
            fn f(r: R) { r.read_line(b); r.read(b); }
            fn g(r: R) -> Result<u8> { r.read(b).context(x) }
        ";
        let found = sample_report::messages(code, ID);
        let [first, second] = found.as_slice() else {
            panic!("there are two traits: {found:?}");
        };
        assert!(first.contains("`BufRead`") && second.contains("`Context`"));
        let renamed = "use std::fmt::Write as W;\nfn f(o: &mut impl W) { o.write_str(x); }\n";
        assert_eq!(sample_report::lines(renamed, ID), [0; 0]);
    }

    #[test]
    fn a_trait_used_widely_or_by_name_stays_at_the_top() {
        let two = "use std::io::Read;\nfn f(r: R) { r.read(b); }\nfn g(r: R) { r.chain(b); }\n";
        assert_eq!(sample_report::lines(two, ID), [0; 0]);
        let shared = r"
            use std::fmt::Write;
            static A: B = g(|t| t.write_str(x));
            fn f(t: T) { t.write_str(x); }
        ";
        assert_eq!(sample_report::lines(shared, ID), [0; 0]);
        let bound = "use std::io::Read;\nfn f(r: impl Read) { r.read(b); }\n";
        assert_eq!(sample_report::lines(bound, ID), [0; 0]);
    }

    #[test]
    fn traits_for_one_platform_are_checked_too() {
        for (path, method) in [
            ("unix::ffi::OsStrExt", "as_bytes"),
            ("unix::process::CommandExt", "exec"),
            ("windows::fs::MetadataExt", "file_size"),
            ("windows::process::CommandExt", "creation_flags"),
        ] {
            let code = format!("use std::os::{path};\nfn f(x: X) {{ x.{method}(); }}\n");
            assert_eq!(sample_report::lines(&code, ID), [1], "{path}");
        }
    }
}
