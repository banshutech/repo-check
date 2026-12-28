use super::Nodes;
use syn::spanned::Spanned;
use syn::{Attribute, Generics};

pub struct TypeDefinition<'ast> {
    pub attributes: &'ast [Attribute],
    pub generics: &'ast Generics,
    pub item: &'ast dyn Spanned,
}

impl<'ast> Nodes<'ast> {
    pub fn type_definitions(&self) -> Vec<TypeDefinition<'ast>> {
        let mut found = Vec::new();
        for item in &self.structs {
            found.push(TypeDefinition {
                attributes: &item.attrs,
                generics: &item.generics,
                item: *item,
            });
        }
        for item in &self.enums {
            found.push(TypeDefinition {
                attributes: &item.attrs,
                generics: &item.generics,
                item: *item,
            });
        }
        for item in &self.unions {
            found.push(TypeDefinition {
                attributes: &item.attrs,
                generics: &item.generics,
                item: *item,
            });
        }
        found
    }
}
