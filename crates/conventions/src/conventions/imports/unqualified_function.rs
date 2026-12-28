use crate::syntax::{Nodes, ParsedFile, RustPath, imports};
use crate::violation::Violation;
use std::collections::BTreeSet;
use syn::ext::IdentExt;
use syn::{Expr, Path};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let functions = functions_without_module(file);
    let mut violations = Vec::new();
    for item in &file.nodes.uses {
        if imports::is_re_export(item) {
            continue;
        }
        for import in imports::list(&item.tree) {
            let name = import.name.unwrap_or_default();
            if functions.contains(&name) {
                let names = import.path.names();
                let call = names[names.len().saturating_sub(2)..].join("::");
                let message = format!(
                    "関数 `{name}` をインポートしています。`{call}()` と呼び出してください。"
                );
                violations.push(file.violation_at(imports::start_span(item), &message));
            }
        }
    }
    violations
}

fn functions_without_module(file: &ParsedFile<'_>) -> BTreeSet<String> {
    let nodes = &file.nodes;
    let outside_macros = Nodes::collect_from(file.ast, &[]);
    let values = outside_macros.expression_paths.iter();
    let mut found: BTreeSet<String> = values.filter_map(|value| only_name(&value.path)).collect();
    for binding in &nodes.bindings {
        found.remove(&binding.ident.unraw().to_string());
    }
    for call in &nodes.calls {
        if let Expr::Path(function) = &*call.func {
            found.extend(only_name(&function.path));
        }
    }
    for function in &nodes.free_functions {
        found.remove(&function.sig.ident.unraw().to_string());
    }
    for path in &nodes.paths {
        if path.segments.len() > 1 {
            found.remove(RustPath::new(path).root());
        }
    }
    found.retain(|name| name.starts_with(|first: char| first.is_ascii_lowercase()));
    found
}

fn only_name(path: &Path) -> Option<String> {
    match RustPath::new(path).names() {
        [name] => Some(name.clone()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn functions_are_called_through_their_module() {
        let code = r"
            use std::mem::take;
            use std::mem;
            use std::mem::swap as exchange;
            use std::process::id;
            pub use std::mem::replace;
            fn f(a: &mut u8, b: &mut u8) {
                assert_eq!(take(a), mem::take(b));
                [1].map(exchange);
                let id = 1;
                g(id);
                let args = args();
            }
            use repository::text;
            fn text() { text(); text::upper(); }
            use std::env::args;
        ";
        assert_eq!(
            sample_report::lines(code, "unqualified-function"),
            [1, 3, 15]
        );
        let renamed = &sample_report::messages(code, "unqualified-function")[1];
        assert!(renamed.contains("`mem::swap()`"), "{renamed}");
    }

    #[test]
    fn a_function_is_known_by_its_name_alone() {
        let code = r"
            use std::mem::size_of;
            use std::mem::align_of;
            use crate::a::r#match;
            fn f() { size_of::<u8>(); r#match(1); [1].map(align_of::<u8>); }
        ";
        assert_eq!(
            sample_report::lines(code, "unqualified-function"),
            [1, 2, 3]
        );
    }

    #[test]
    fn a_name_given_to_a_macro_may_be_a_module() {
        let code = "use crate::shapes;\nfn f() { register!(shapes); }\n";
        assert_eq!(sample_report::lines(code, "unqualified-function"), [0; 0]);
    }
}
