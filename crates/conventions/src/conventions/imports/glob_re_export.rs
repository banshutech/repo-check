use crate::syntax::{ParsedFile, RustPath, imports};
use crate::violation::Violation;
use syn::Item;
use syn::ext::IdentExt;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for list in file.item_lists() {
        let children = child_modules(list.items);
        for item in list.items {
            let Item::Use(item) = item else {
                continue;
            };
            let is_child = |path: &RustPath| {
                let names = path.names();
                let names = names.strip_prefix(&["self".to_owned()]).unwrap_or(names);
                matches!(names, [child] if children.contains(child))
            };
            let globs = imports::glob_paths(&item.tree);
            if imports::is_re_export(item) && !globs.iter().all(is_child) {
                let message = if globs.iter().any(imports::is_enum) {
                    "enum のバリアントを `*` で再エクスポートしています。`型::バリアント` と書いてください。"
                } else {
                    "`*` で再エクスポートしています。名前を列挙してください。"
                };
                violations.push(file.violation_at(imports::start_span(item), message));
            }
        }
    }
    violations
}

fn child_modules(items: &[Item]) -> Vec<String> {
    let mut names = Vec::new();
    for item in items {
        if let Item::Mod(module) = item {
            names.push(module.ident.unraw().to_string());
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn only_children_may_be_re_exported_with_a_star() {
        let code = r"
            mod a;
            mod b {
                pub use self::c::*;
                pub use super::a::*;
                mod c;
            }
            pub use a::*;
            pub(crate) use a::inner::*;
            pub use std::fmt::*;
            use std::io::*;
        ";
        assert_eq!(sample_report::lines(code, "glob-re-export"), [4, 8, 9]);
        let found = sample_report::messages("pub use Color::*;\n", "glob-re-export");
        assert!(found[0].contains("型::バリアント"), "{found:?}");
    }
}
