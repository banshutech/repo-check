use super::Nodes;
use syn::spanned::Spanned;
use syn::{Attribute, Field, Generics, Ident, Visibility};

pub struct TypeDefinition<'ast> {
    pub name: &'ast Ident,
    pub is_public: bool,
    pub attributes: &'ast [Attribute],
    pub generics: &'ast Generics,
    pub fields: Vec<&'ast Field>,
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
                fields: item.fields.iter().collect(),
                item: *item,
            });
        }
        for item in &self.enums {
            let variants = item.variants.iter();
            found.push(TypeDefinition {
                name: &item.ident,
                is_public: is_public(&item.vis),
                attributes: &item.attrs,
                generics: &item.generics,
                fields: variants.flat_map(|variant| &variant.fields).collect(),
                item: *item,
            });
        }
        for item in &self.unions {
            found.push(TypeDefinition {
                name: &item.ident,
                is_public: is_public(&item.vis),
                attributes: &item.attrs,
                generics: &item.generics,
                fields: item.fields.named.iter().collect(),
                item: *item,
            });
        }
        found
    }
}
