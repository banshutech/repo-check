use super::Nodes;
use syn::Attribute;
use syn::spanned::Spanned;

pub struct TypeDefinition<'ast> {
    pub attributes: &'ast [Attribute],
    pub item: &'ast dyn Spanned,
}

impl<'ast> Nodes<'ast> {
    pub fn type_definitions(&self) -> Vec<TypeDefinition<'ast>> {
        let mut found = Vec::new();
        for item in &self.structs {
            found.push(TypeDefinition {
                attributes: &item.attrs,
                item: *item,
            });
        }
        for item in &self.enums {
            found.push(TypeDefinition {
                attributes: &item.attrs,
                item: *item,
            });
        }
        for item in &self.unions {
            found.push(TypeDefinition {
                attributes: &item.attrs,
                item: *item,
            });
        }
        found
    }
}
