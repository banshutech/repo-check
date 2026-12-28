use super::{Nodes, RustPath, names};
use proc_macro2::Span;
use syn::ext::IdentExt;
use syn::{ItemUse, UseTree, Visibility};

const CRATES_WITH_CAPITALIZED_MODULES: &[&str] = &["windows", "windows_sys"];

#[derive(Debug, Clone)]
pub struct Import {
    pub path: RustPath,
    pub name: Option<String>,
}

impl Nodes<'_> {
    pub fn imports(&self) -> Vec<Import> {
        let uses = self.uses.iter();
        uses.flat_map(|item| list(&item.tree)).collect()
    }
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
            name: None,
        }),
        UseTree::Name(name) if name.ident == "self" => found.push(Import {
            path: parents.clone(),
            name: Some(parents.last().to_owned()),
        }),
        UseTree::Name(name) => found.push(Import {
            path: parents.child(&name.ident),
            name: Some(name.ident.unraw().to_string()),
        }),
        UseTree::Rename(rename) if rename.ident == "self" => found.push(Import {
            path: parents.clone(),
            name: Some(rename.rename.unraw().to_string()),
        }),
        UseTree::Rename(rename) => found.push(Import {
            path: parents.child(&rename.ident),
            name: Some(rename.rename.unraw().to_string()),
        }),
    }
}

pub fn glob_paths(tree: &UseTree) -> Vec<RustPath> {
    list(tree)
        .into_iter()
        .filter(|import| import.name.is_none())
        .map(|import| import.path)
        .collect()
}

pub fn is_enum(path: &RustPath) -> bool {
    !has_capitalized_modules(path) && names::is_pascal_case(path.last())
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

pub const fn is_re_export(item: &ItemUse) -> bool {
    !matches!(item.vis, Visibility::Inherited)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(text: &str) -> Vec<(String, Option<String>)> {
        let item: ItemUse = syn::parse_str(text).expect("the text is an import");
        list(&item.tree)
            .into_iter()
            .map(|import| (import.path.to_string(), import.name))
            .collect()
    }

    #[test]
    fn lists_paths_and_the_names_they_bind() {
        let name = |path: &str, name: &str| (path.to_owned(), Some(name.to_owned()));
        assert_eq!(
            listed("use a::{b::{self, C}, d as e, f::{self as g, *}};"),
            [
                name("a::b", "b"),
                name("a::b::C", "C"),
                name("a::d", "e"),
                name("a::f", "g"),
                ("a::f".to_owned(), None),
            ]
        );
    }
}
