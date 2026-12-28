use crate::syntax::{ParsedFile, RustPath, imports};
use crate::violation::Violation;
use syn::{Item, ItemUse, Stmt};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for list in file.item_lists() {
        let is_parent = |path: &RustPath| !list.is_whole_file && path.is("super");
        for item in list.items {
            if let Item::Use(item) = item
                && !imports::is_re_export(item)
            {
                violations.extend(check_import(file, item, &is_parent));
            }
        }
    }
    let statements = file.nodes.blocks.iter().flat_map(|block| &block.stmts);
    for statement in statements {
        if let Stmt::Item(Item::Use(item)) = statement {
            violations.extend(check_import(file, item, &|_| false));
        }
    }
    violations
}

fn check_import(
    file: &ParsedFile<'_>,
    item: &ItemUse,
    is_allowed: &dyn Fn(&RustPath) -> bool,
) -> Option<Violation> {
    let globs = imports::glob_paths(&item.tree);
    if globs.iter().all(is_allowed) {
        return None;
    }
    let message = if globs.iter().any(imports::is_enum) {
        "enum のバリアントを `*` でインポートしています。`型::バリアント` と書いてください。"
    } else {
        "`*` でインポートしています。名前を列挙してください。"
    };
    Some(file.violation_at(imports::start_span(item), message))
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn only_an_inline_module_may_import_its_parent() {
        let code = r"
            use std::io::prelude::*;
            use super::*;
            mod a {
                use super::*;
                fn f() {
                    use std::fmt::*;
                }
            }
        ";
        assert_eq!(sample_report::lines(code, "glob-import"), [1, 2, 6]);
    }

    #[test]
    fn nothing_is_re_exported_from_a_function() {
        let code = r"
            pub use std::fmt::*;
            fn f() {
                pub use std::io::*;
            }
        ";
        assert_eq!(sample_report::lines(code, "glob-import"), [3]);
    }

    #[test]
    fn variants_are_not_listed_either() {
        let found = sample_report::messages("use Color::*;\n", "glob-import");
        assert!(found[0].contains("型::バリアント"), "{found:?}");
        let found = sample_report::messages("use windows::Win32::Foundation::*;\n", "glob-import");
        assert!(found[0].contains("名前を列挙"), "{found:?}");
    }
}
