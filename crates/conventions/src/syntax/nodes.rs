use super::rust_path;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{
    Attribute, Block, BoundLifetimes, ConstParam, Expr, ExprBinary, ExprCall, ExprField,
    ExprForLoop, ExprIf, ExprIndex, ExprLet, ExprMatch, ExprMethodCall, ExprPath, ExprRange,
    ExprWhile, Field, File, ImplItemType, ItemConst, ItemEnum, ItemFn, ItemForeignMod, ItemImpl,
    ItemMacro, ItemMod, ItemStatic, ItemStruct, ItemTrait, ItemType, ItemUnion, ItemUse, Local,
    Macro, PatIdent, Path, Token, TraitItemConst, Type, TypeParamBound, UseRename,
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
    aliases: visit_item_type(ItemType);
    binaries: visit_expr_binary(ExprBinary);
    bindings: visit_pat_ident(PatIdent);
    blocks: visit_block(Block);
    calls: visit_expr_call(ExprCall);
    const_parameters: visit_const_param(ConstParam);
    consts: visit_item_const(ItemConst);
    data_fields: visit_field(Field);
    enums: visit_item_enum(ItemEnum);
    expression_paths: visit_expr_path(ExprPath);
    extern_blocks: visit_item_foreign_mod(ItemForeignMod);
    field_accesses: visit_expr_field(ExprField);
    for_loops: visit_expr_for_loop(ExprForLoop);
    free_functions: visit_item_fn(ItemFn);
    ifs: visit_expr_if(ExprIf);
    impl_types: visit_impl_item_type(ImplItemType);
    impls: visit_item_impl(ItemImpl);
    indexes: visit_expr_index(ExprIndex);
    let_expressions: visit_expr_let(ExprLet);
    let_statements: visit_local(Local);
    lifetime_binders: visit_bound_lifetimes(BoundLifetimes);
    macro_calls: visit_macro(Macro);
    macro_items: visit_item_macro(ItemMacro);
    matches: visit_expr_match(ExprMatch);
    method_calls: visit_expr_method_call(ExprMethodCall);
    modules: visit_item_mod(ItemMod);
    paths: visit_path(Path);
    ranges: visit_expr_range(ExprRange);
    renames: visit_use_rename(UseRename);
    statics: visit_item_static(ItemStatic);
    structs: visit_item_struct(ItemStruct);
    trait_bounds: visit_type_param_bound(TypeParamBound);
    trait_consts: visit_trait_item_const(TraitItemConst);
    traits: visit_item_trait(ItemTrait);
    types: visit_type(Type);
    unions: visit_item_union(ItemUnion);
    uses: visit_item_use(ItemUse);
    whiles: visit_expr_while(ExprWhile);
}

impl<'ast> Nodes<'ast> {
    pub fn collect_from(file: &'ast File, macro_arguments: &'ast [Expr]) -> Self {
        let mut nodes = Self::default();
        nodes.visit_file(file);
        for argument in macro_arguments {
            nodes.visit_expr(argument);
        }
        nodes
    }
}

pub fn find_macro_arguments(file: &File) -> Vec<Expr> {
    let mut nodes = Nodes::default();
    nodes.visit_file(file);
    collect_arguments(&nodes)
}

fn collect_arguments(nodes: &Nodes<'_>) -> Vec<Expr> {
    let mut found = Vec::new();
    for call in &nodes.macro_calls {
        for argument in parse_arguments(call) {
            let mut inner = Nodes::default();
            inner.visit_expr(&argument);
            let nested = collect_arguments(&inner);
            found.push(argument);
            found.extend(nested);
        }
    }
    found
}

fn parse_arguments(call: &Macro) -> Vec<Expr> {
    if ["quote", "parse_quote"]
        .iter()
        .any(|name| rust_path::last_name_is(&call.path, name))
    {
        return Vec::new();
    }
    let listed = call.parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated);
    let repeated = || call.parse_body_with(Punctuated::<Expr, Token![;]>::parse_terminated);
    let listed = listed.map(|arguments| arguments.into_iter().collect());
    let repeated = |_| repeated().map(|arguments| arguments.into_iter().collect());
    listed.or_else(repeated).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::SyntaxTree;

    fn calls(text: &str) -> usize {
        let tree = SyntaxTree::parse(text).expect("the text is Rust");
        Nodes::collect_from(&tree.file, &tree.macro_arguments)
            .calls
            .len()
    }

    #[test]
    fn arguments_of_macros_are_searched_too() {
        assert_eq!(calls("fn f() { a(); assert!(b(), \"{}\", c()); }"), 3);
        assert_eq!(calls("fn f() { vec![a(); 2]; vec![vec![b()]]; }"), 2);
    }

    #[test]
    fn generated_code_is_not_searched() {
        assert_eq!(calls("fn f() { quote!(a()); parse_quote!(b()); }"), 0);
    }
}
