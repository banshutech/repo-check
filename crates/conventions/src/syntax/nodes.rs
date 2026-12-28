use syn::visit::{self, Visit};
use syn::{File, Macro};

macro_rules! define_nodes {
    ($($field:ident: $visit:ident($node:ty);)*) => {
        #[derive(Default)]
        pub struct Nodes<'ast> {
            $(pub $field: Vec<&'ast $node>,)*
        }

        impl<'ast> Visit<'ast> for Nodes<'ast> {
            $(fn $visit(&mut self, node: &'ast $node) {
                self.$field.push(node);
                visit::$visit(self, node);
            })*
        }
    };
}

define_nodes! {
    macro_calls: visit_macro(Macro);
}

impl<'ast> Nodes<'ast> {
    pub fn collect_from(file: &'ast File) -> Self {
        let mut nodes = Self::default();
        nodes.visit_file(file);
        nodes
    }
}
