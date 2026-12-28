use crate::syntax::{ParsedFile, RustPath, names, types};
use crate::violation::Violation;
use proc_macro2::Span;
use std::collections::BTreeSet;
use syn::Path;
use syn::ext::IdentExt;

const AMBIGUOUS: &[&str] = &["Error", "Result"];

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let modules = imported_modules(file);
    let mut violations = Vec::new();
    for path in &file.nodes.paths {
        if has_module(path) && names_a_type(path) {
            violations.push(violation_at_start(file, path));
        }
    }
    for function in &file.nodes.expression_paths {
        let is_function = RustPath::new(&function.path)
            .last()
            .starts_with(|first: char| first.is_ascii_lowercase());
        if is_function
            && has_module(&function.path)
            && !has_type(&function.path)
            && function.path.segments.len() > 2
            && !starts_with_any(&function.path, &modules)
        {
            violations.push(violation_at_start(file, &function.path));
        }
    }
    violations
}

fn imported_modules(file: &ParsedFile<'_>) -> BTreeSet<String> {
    let imports = file.nodes.imports().into_iter();
    let mut modules: BTreeSet<String> = imports.filter_map(|import| import.name).collect();
    for module in &file.nodes.modules {
        modules.insert(module.ident.unraw().to_string());
    }
    modules
}

fn has_module(path: &Path) -> bool {
    let names = RustPath::new(path);
    let is_module = names.root().starts_with(|c: char| c.is_ascii_lowercase());
    let is_short = names.names().len() == 1 || is_primitive(names.root());
    let is_from_root = path.leading_colon.is_some() && names.names().len() > 1;
    is_from_root || (is_module && !is_short)
}

fn is_primitive(name: &str) -> bool {
    name == "str" || types::PRIMITIVES.contains(&name)
}

fn starts_with_any(path: &Path, modules: &BTreeSet<String>) -> bool {
    path.leading_colon.is_none() && modules.contains(RustPath::new(path).root())
}

fn has_type(path: &Path) -> bool {
    let names = RustPath::new(path);
    names.names().iter().any(|name| names::is_type_name(name))
}

fn names_a_type(path: &Path) -> bool {
    let path = RustPath::new(path);
    let names = path.names();
    let first_type = names.iter().position(|name| names::is_type_name(name));
    first_type.is_some_and(|index| index != 1 || !AMBIGUOUS.contains(&names[index].as_str()))
}

fn violation_at_start(file: &ParsedFile<'_>, path: &Path) -> Violation {
    let span = path.segments.first().map(|segment| segment.ident.span());
    let span = span.unwrap_or_else(Span::call_site);
    let message = format!(
        "`{}` のパスが長すぎます。`use` して、型は型名だけ、関数は `モジュール::関数` と書いてください。",
        RustPath::new(path)
    );
    file.violation_at(span, &message)
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn types_and_functions_need_an_import() {
        let code = r"
            use std::fmt;
            mod local { pub struct Item; }
            fn a(x: regex::Regex) -> std::collections::HashMap<u8, u8> { todo!() }
            fn b(x: fmt::Display, y: local::Item, z: serde_json::Error) -> anyhow::Result<()> {
                std::mem::take(x);
                quote!(::std::option::Option::None);
                syn::Error::new(1);
                tokio::spawn(y);
                fmt::format(z);
                str::from_utf8(z);
                assert!(crate::Color::Red == y);
                let max = u8::MAX + std::f64::consts::PI;
            }
            impl std::fmt::Display for X {}
            #[derive(thiserror::Error)]
            struct S;
            fn c() -> std::io::Error { ::a::Bee }
            fn d(x: Option<u8>) { x.map(std::mem::take); x.map(fmt::format); }
            fn e<S: Iterator>(x: <S>::Item) {}
        ";
        assert_eq!(
            sample_report::lines(code, "full-path"),
            [3, 3, 4, 4, 5, 11, 14, 17, 17, 18]
        );
    }

    #[test]
    fn a_path_from_an_imported_module_may_be_long() {
        let code = r"
            use std::os;
            mod shapes;
            fn f() {
                os::unix::fs::symlink(a, b);
                shapes::round::draw();
                std::os::unix::fs::symlink(a, b);
                other::round::draw();
            }
        ";
        assert_eq!(sample_report::lines(code, "full-path"), [6, 7]);
    }
}
