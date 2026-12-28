use super::child_module::ChildModule;
use super::public_method::PublicMethod;
use super::trait_impl::TraitImpl;
use crate::syntax::{Nodes, SyntaxTree, test_code};
use syn::Item;
use syn::ext::IdentExt;

#[derive(Debug)]
pub struct SourceSummary {
    pub children: Vec<ChildModule>,
    pub trait_impls: Vec<TraitImpl>,
    pub public_methods: Vec<PublicMethod>,
    pub has_tests: bool,
}

impl SourceSummary {
    pub fn new(tree: &SyntaxTree) -> Self {
        let mut attributes = tree.expanded_attributes.iter();
        let nodes = Nodes::collect_from(&tree.file, &[]);
        let blocks = nodes.impls.iter();
        let mut summary = Self {
            children: Vec::new(),
            trait_impls: TraitImpl::list_in(&nodes),
            public_methods: blocks
                .flat_map(|block| PublicMethod::list_in(block))
                .collect(),
            has_tests: attributes.any(|attribute| test_code::is_test_attribute(&attribute.meta)),
        };
        let is_test_file = tree.file.attrs.iter().any(test_code::marks_test_code);
        summary.add_children(&tree.file.items, &[], is_test_file);
        summary
    }

    fn add_children(&mut self, items: &[Item], parents: &[String], is_test: bool) {
        for item in items {
            if let Item::Mod(module) = item {
                let names = [parents, &[module.ident.unraw().to_string()]].concat();
                let is_test = is_test || module.attrs.iter().any(test_code::marks_test_code);
                match &module.content {
                    Some((_, items)) => self.add_children(items, &names, is_test),
                    None => self.children.push(ChildModule { names, is_test }),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary(text: &str) -> SourceSummary {
        let tree = SyntaxTree::parse(text).expect("the text is Rust");
        SourceSummary::new(&tree)
    }

    #[test]
    fn modules_in_other_files_are_listed_with_their_parents() {
        let text = "mod a; pub(super) mod r#type; #[cfg(test)] mod t; mod b { mod c; }";
        let children = summary(text).children;
        let names: Vec<String> = children.iter().map(|child| child.names.join("/")).collect();
        assert_eq!(names, ["a", "type", "t", "b/c"]);
        let are_tests: Vec<bool> = children.iter().map(|child| child.is_test).collect();
        assert_eq!(are_tests, [false, false, true, false]);
    }

    #[test]
    fn a_test_may_have_the_attribute_of_another_crate() {
        assert!(summary("#[test]\nfn a() {}").has_tests);
        assert!(summary("#[tokio::test(flavor = \"multi_thread\")]\nasync fn a() {}").has_tests);
        assert!(summary("#[rstest]\nfn a() {}").has_tests);
        assert!(summary("proptest! { #[test] fn a(x in 0..1) {} }").has_tests);
        assert!(!summary("#[cfg(test)]\nfn a() { own::test(); }").has_tests);
        assert!(!summary("const A: &str = \"\n#[test]\n\";").has_tests);
    }

    #[test]
    fn types_inside_a_function_have_traits_too() {
        let text = "fn f() { #[derive(Clone)] struct A; impl Drop for A {} }";
        let impls = summary(text).trait_impls.into_iter();
        let names: Vec<String> = impls.map(|found| found.trait_name).collect();
        assert_eq!(names, ["Clone", "Drop"]);
    }
}
