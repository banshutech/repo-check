use syn::visit::{self, Visit};
use syn::{
    Attribute, Block, File, ItemEnum, ItemForeignMod, ItemMod, ItemStruct, ItemUnion, ItemUse,
    Macro, Path,
};

macro_rules! define_nodes {
    ($($field:ident: $visit:ident($node:ty);)*) => {
        #[derive(Default)]
        pub struct Nodes<'ast> {
            pub attributes: Vec<&'ast Attribute>,
            $(pub $field: Vec<&'ast $node>,)*
        }

        impl<'ast> Visit<'ast> for Nodes<'ast> {
            fn visit_attribute(&mut self, attribute: &'ast Attribute) {
                self.attributes.push(attribute);
            }

            $(fn $visit(&mut self, node: &'ast $node) {
                self.$field.push(node);
                visit::$visit(self, node);
            })*
        }
    };
}

define_nodes! {
    blocks: visit_block(Block);
    enums: visit_item_enum(ItemEnum);
    extern_blocks: visit_item_foreign_mod(ItemForeignMod);
    macro_calls: visit_macro(Macro);
    modules: visit_item_mod(ItemMod);
    paths: visit_path(Path);
    structs: visit_item_struct(ItemStruct);
    unions: visit_item_union(ItemUnion);
    uses: visit_item_use(ItemUse);
}

impl<'ast> Nodes<'ast> {
    pub fn collect_from(file: &'ast File) -> Self {
        let mut nodes = Self::default();
        nodes.visit_file(file);
        nodes
    }
}
