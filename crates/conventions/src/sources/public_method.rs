use crate::syntax::{Function, types};
use syn::ItemImpl;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicMethod {
    pub owner: String,
    pub name: String,
    pub returned_type: String,
}

impl PublicMethod {
    pub fn list_in(block: &ItemImpl) -> Vec<Self> {
        let Some(owner) = types::name(&block.self_ty) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        for function in Function::list_in(block) {
            if function.is_public()
                && function.signature.receiver().is_some()
                && let Some(returned) = function.return_type().and_then(types::name)
            {
                found.push(Self {
                    owner: owner.to_string(),
                    name: function.name(),
                    returned_type: returned.to_string(),
                });
            }
        }
        found
    }
}
