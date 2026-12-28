use super::ParsedFile;
use proc_macro2::Ident;
use syn::ImplItem;

impl<'ast> ParsedFile<'ast> {
    pub fn declared_non_type_names(&self) -> Vec<&'ast Ident> {
        let nodes = &self.nodes;
        let bindings = nodes.bindings.iter().map(|item| &item.ident);
        let fields = nodes.data_fields.iter();
        let macros = nodes.macro_items.iter();
        let functions = nodes.functions_outside_trait_impls().into_iter();
        let mut found = Vec::new();
        found.extend(functions.map(|function| &function.signature.ident));
        found.extend(bindings.filter(|name| !starts_with_capital(name)));
        found.extend(nodes.consts.iter().map(|item| &item.ident));
        found.extend(nodes.modules.iter().map(|item| &item.ident));
        found.extend(nodes.statics.iter().map(|item| &item.ident));
        found.extend(fields.filter_map(|field| field.ident.as_ref()));
        found.extend(macros.filter_map(|item| item.ident.as_ref()));
        found.extend(nodes.const_parameters.iter().map(|item| &item.ident));
        found.extend(nodes.renames.iter().map(|item| &item.rename));
        found.extend(nodes.trait_consts.iter().map(|item| &item.ident));
        let own_impls = nodes.impls.iter().filter(|block| block.trait_.is_none());
        let impl_items = own_impls.flat_map(|block| &block.items);
        for item in impl_items {
            if let ImplItem::Const(item) = item {
                found.push(&item.ident);
            }
        }
        found
    }
}

fn starts_with_capital(name: &Ident) -> bool {
    let name = name.to_string();
    name.starts_with(|first: char| first.is_ascii_uppercase())
}
