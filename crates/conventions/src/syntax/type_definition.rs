use super::Nodes;
use syn::spanned::Spanned;
use syn::{Attribute, Generics, Ident, Visibility};

pub struct TypeDefinition<'ast> {
    pub name: &'ast Ident,
    pub is_public: bool,
    pub attributes: &'ast [Attribute],
    pub generics: &'ast Generics,
    pub item: &'ast dyn Spanned,
}

fn is_public(visibility: &Visibility) -> bool {
    matches!(visibility, Visibility::Public(_))
}

impl<'ast> Nodes<'ast> {
    pub fn type_definitions(&self) -> Vec<TypeDefinition<'ast>> {
        let mut found = Vec::new();
        for item in &self.structs {
            found.push(TypeDefinition {
                name: &item.ident,
                is_public: is_public(&item.vis),
                attributes: &item.attrs,
                generics: &item.generics,
                item: *item,
            });
        }
        for item in &self.enums {
            found.push(TypeDefinition {
                name: &item.ident,
                is_public: is_public(&item.vis),
                attributes: &item.attrs,
                generics: &item.generics,
                item: *item,
            });
        }
        for item in &self.unions {
            found.push(TypeDefinition {
                name: &item.ident,
                is_public: is_public(&item.vis),
                attributes: &item.attrs,
                generics: &item.generics,
                item: *item,
            });
        }
        found
    }
}
