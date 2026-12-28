use super::Nodes;
use syn::{Block, ImplItem, ItemImpl, Signature, TraitItem};

pub struct Function<'ast> {
    pub signature: &'ast Signature,
    pub body: Option<&'ast Block>,
    pub owner: Owner,
}

pub enum Owner {
    Module,
    Type,
    Trait,
    TraitImpl,
}

impl<'ast> Function<'ast> {
    pub fn list_in(block: &'ast ItemImpl) -> Vec<Self> {
        let mut found = Vec::new();
        for item in &block.items {
            if let ImplItem::Fn(item) = item {
                found.push(Self {
                    signature: &item.sig,
                    body: Some(&item.block),
                    owner: match block.trait_ {
                        Some(_) => Owner::TraitImpl,
                        None => Owner::Type,
                    },
                });
            }
        }
        found
    }
}

impl<'ast> Nodes<'ast> {
    pub fn functions(&self) -> Vec<Function<'ast>> {
        let mut found = Vec::new();
        for item in &self.free_functions {
            found.push(Function {
                signature: &item.sig,
                body: Some(&item.block),
                owner: Owner::Module,
            });
        }
        for block in &self.impls {
            found.extend(Function::list_in(block));
        }
        for item in &self.traits {
            for item in &item.items {
                if let TraitItem::Fn(item) = item {
                    found.push(Function {
                        signature: &item.sig,
                        body: item.default.as_ref(),
                        owner: Owner::Trait,
                    });
                }
            }
        }
        found
    }

    pub fn functions_outside_trait_impls(&self) -> Vec<Function<'ast>> {
        let mut functions = self.functions();
        functions.retain(|function| !matches!(function.owner, Owner::TraitImpl));
        functions
    }
}
