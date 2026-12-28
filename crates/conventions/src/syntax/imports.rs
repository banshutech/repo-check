use super::{RustPath, names};
use proc_macro2::Span;
use syn::{ItemUse, UseTree, Visibility};

const CRATES_WITH_CAPITALIZED_MODULES: &[&str] = &["windows", "windows_sys"];

#[derive(Debug, Clone)]
pub struct Import {
    pub path: RustPath,
}

pub fn list(tree: &UseTree) -> Vec<Import> {
    let mut found = Vec::new();
    collect_imports(tree, &RustPath::default(), &mut found);
    found
}

fn collect_imports(tree: &UseTree, parents: &RustPath, found: &mut Vec<Import>) {
    match tree {
        UseTree::Path(path) => collect_imports(&path.tree, &parents.child(&path.ident), found),
        UseTree::Group(group) => {
            for item in &group.items {
                collect_imports(item, parents, found);
            }
        }
        UseTree::Glob(_) => found.push(Import {
            path: parents.clone(),
        }),
        UseTree::Name(name) if name.ident == "self" => found.push(Import {
            path: parents.clone(),
        }),
        UseTree::Name(name) => found.push(Import {
            path: parents.child(&name.ident),
        }),
        UseTree::Rename(rename) if rename.ident == "self" => found.push(Import {
            path: parents.clone(),
        }),
        UseTree::Rename(rename) => found.push(Import {
            path: parents.child(&rename.ident),
        }),
    }
}

pub fn is_variant(path: &RustPath) -> bool {
    let [.., parent, name] = path.names() else {
        return false;
    };
    !has_capitalized_modules(path) && names::is_pascal_case(parent) && names::is_pascal_case(name)
}

fn has_capitalized_modules(path: &RustPath) -> bool {
    CRATES_WITH_CAPITALIZED_MODULES.contains(&path.root())
}

pub fn start_span(item: &ItemUse) -> Span {
    visibility_span(&item.vis).unwrap_or(item.use_token.span)
}

fn visibility_span(visibility: &Visibility) -> Option<Span> {
    match visibility {
        Visibility::Public(token) => Some(token.span),
        Visibility::Restricted(restricted) => Some(restricted.pub_token.span),
        Visibility::Inherited => None,
    }
}
