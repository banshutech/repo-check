use crate::syntax::{ParsedFile, imports};
use crate::violation::Violation;
use syn::UseTree;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for item in &file.nodes.uses {
        let problem = if has_path_in_braces(&item.tree) {
            "`use` の `{}` の中にパスがあります。"
        } else if matches!(item.tree, UseTree::Group(_)) {
            "`use` が `{}` で始まっています。"
        } else {
            continue;
        };
        let message = format!("{problem}`use` を分けてください。");
        violations.push(file.violation_at(imports::start_span(item), &message));
    }
    violations
}

fn has_path_in_braces(tree: &UseTree) -> bool {
    match tree {
        UseTree::Path(path) => has_path_in_braces(&path.tree),
        UseTree::Group(group) => group.items.iter().any(contains_path),
        UseTree::Name(_) | UseTree::Rename(_) | UseTree::Glob(_) => false,
    }
}

fn contains_path(tree: &UseTree) -> bool {
    match tree {
        UseTree::Path(_) => true,
        UseTree::Group(group) => group.items.iter().any(contains_path),
        UseTree::Name(_) | UseTree::Rename(_) | UseTree::Glob(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn braces_may_hold_names_only() {
        let code = r"
            use a::{b, c as d, self};
            use a::{b::c, d};
            use {a::b, c};
            #[cfg(unix)]
            use a::b::{c, d::{e, f}};
            fn f() {
                pub use a::{{b::c}};
            }
        ";
        assert_eq!(sample_report::lines(code, "nested-import"), [2, 3, 5, 7]);
    }

    #[test]
    fn braces_do_not_start_an_import() {
        let found = sample_report::messages("use {std, core as c};\n", "nested-import").concat();
        assert!(found.contains("`{}` で始まっています"), "{found}");
    }
}
