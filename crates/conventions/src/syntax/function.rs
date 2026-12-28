use super::Nodes;
use syn::{Block, ImplItem, TraitItem};

pub struct Function<'ast> {
    pub body: Option<&'ast Block>,
}

impl<'ast> Nodes<'ast> {
    pub fn functions(&self) -> Vec<Function<'ast>> {
        let mut found = Vec::new();
        for item in &self.free_functions {
            found.push(Function {
                body: Some(&item.block),
            });
        }
        let items = self.impls.iter().flat_map(|block| &block.items);
        for item in items {
            if let ImplItem::Fn(item) = item {
                found.push(Function {
                    body: Some(&item.block),
                });
            }
        }
        let items = self.traits.iter().flat_map(|item| &item.items);
        for item in items {
            if let TraitItem::Fn(item) = item {
                found.push(Function {
                    body: item.default.as_ref(),
                });
            }
        }
        found
    }
}
