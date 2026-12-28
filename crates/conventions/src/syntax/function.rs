use super::{Nodes, tokens, types};
use quote::ToTokens;
use syn::{
    Block, Expr, FnArg, Ident, ImplItem, ItemImpl, Pat, PatType, ReceiverKind, Signature, Stmt,
    TraitItem, Type, TypeParamBound, Visibility,
};

pub struct Function<'ast> {
    pub signature: &'ast Signature,
    pub body: Option<&'ast Block>,
    pub owner: Owner<'ast>,
    visibility: Option<&'ast Visibility>,
}

pub enum Owner<'ast> {
    Module,
    Type(&'ast ItemImpl),
    Trait,
    TraitImpl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Borrow {
    Shared,
    Mutable,
}

pub struct Parameter<'ast> {
    pub name: String,
    pub ty: &'ast Type,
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
                        None => Owner::Type(block),
                    },
                    visibility: Some(&item.vis),
                });
            }
        }
        found
    }

    pub fn name(&self) -> String {
        self.signature.ident.to_string()
    }

    pub fn is_public(&self) -> bool {
        let is_pub = matches!(self.visibility, Some(Visibility::Public(_)));
        is_pub || matches!(self.owner, Owner::Trait)
    }

    pub fn return_type(&self) -> Option<&'ast Type> {
        types::return_type(&self.signature.output)
    }

    pub fn returns_self(&self) -> bool {
        let made = self.return_type().map(types::constructed_type);
        made.is_some_and(|made| self.is_own_type(made))
    }

    pub fn is_own_type(&self, ty: &Type) -> bool {
        let own = self.own_type_name();
        types::local_name(ty).is_some_and(|name| name == "Self" || own == Some(name))
    }

    fn own_type_name(&self) -> Option<&'ast Ident> {
        match self.owner {
            Owner::Type(block) => types::name(&block.self_ty),
            Owner::Module | Owner::Trait | Owner::TraitImpl => None,
        }
    }

    pub fn is_async(&self) -> bool {
        let returned = tokens::idents(self.signature.output.to_token_stream());
        let mut names = returned.iter().map(ToString::to_string);
        self.signature.asyncness.is_some() || names.any(|name| name.ends_with("Future"))
    }

    pub fn is_fallible(&self) -> bool {
        self.return_type()
            .is_some_and(|ty| types::is_result(ty) && types::name(ty) != self.own_type_name())
    }

    pub fn self_borrow(&self) -> Option<Borrow> {
        let kind = &self.signature.receiver()?.kind;
        let mutability = if let ReceiverKind::Reference(_, _, mutability) = kind {
            mutability
        } else if let ReceiverKind::Typed(_, ty) = kind
            && let Type::Reference(reference) = &**ty
            && types::is(&reference.elem, "Self")
        {
            &reference.mutability
        } else {
            return None;
        };
        Some(match mutability {
            Some(_) => Borrow::Mutable,
            None => Borrow::Shared,
        })
    }

    pub fn typed_parameters(&self) -> Vec<&'ast PatType> {
        let inputs = self.signature.inputs.iter();
        let typed = inputs.filter_map(|input| match input {
            FnArg::Typed(typed) => Some(typed),
            FnArg::Receiver(_) => None,
        });
        typed.collect()
    }

    pub fn named_parameters(&self) -> Vec<Parameter<'ast>> {
        let mut found = Vec::new();
        for typed in self.typed_parameters() {
            if let Pat::Ident(name) = &*typed.pat {
                found.push(Parameter {
                    name: name.ident.to_string(),
                    ty: &typed.ty,
                });
            }
        }
        found
    }

    pub fn bounds_of(&self, ty: &'ast Type) -> Vec<&'ast TypeParamBound> {
        if let Type::ImplTrait(ty) = ty {
            return ty.bounds.iter().collect();
        }
        let name = types::name(ty);
        name.map_or_else(Vec::new, |name| {
            types::bounds_of(&self.signature.generics, name)
        })
    }

    pub fn only_expression(&self) -> Option<&'ast Expr> {
        match self.body?.stmts.as_slice() {
            [Stmt::Expr(expression, _)] => Some(expression),
            _ => None,
        }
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
                visibility: Some(&item.vis),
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
                        visibility: None,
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

    pub fn returned_types(&self) -> Vec<&'ast Type> {
        let functions = self.functions_outside_trait_impls().into_iter();
        let returned = functions.filter_map(|function| function.return_type());
        let aliases = self.aliases.iter().map(|item| &*item.ty);
        let associated = self.impl_types.iter().map(|item| &item.ty);
        let types = returned.chain(aliases).chain(associated);
        types.flat_map(types::with_nested_types).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::SyntaxTree;

    fn check(text: &str, test: impl Fn(&Function<'_>) -> bool) -> Vec<bool> {
        let tree = SyntaxTree::parse(text).expect("the text is Rust");
        let functions = Nodes::collect_from(&tree.file, &tree.macro_arguments).functions();
        functions.iter().map(test).collect()
    }

    #[test]
    fn knows_who_owns_a_function() {
        let text = "fn a() {} impl S { fn b() {} } impl T for S { fn c() {} } trait T { fn d(); }";
        let own = Nodes::functions_outside_trait_impls;
        let tree = SyntaxTree::parse(text).expect("the text is Rust");
        let names: Vec<String> = own(&Nodes::collect_from(&tree.file, &tree.macro_arguments))
            .iter()
            .map(Function::name)
            .collect();
        assert_eq!(names, ["a", "b", "d"]);
        assert_eq!(
            check(text, |function| function.is_public()),
            [false, false, false, true]
        );
    }

    #[test]
    fn sees_the_own_type_inside_wrappers() {
        let text = r"impl S {
            fn a() -> Self {}
            fn b() -> Result<S, E> {}
            fn c() -> Option<Arc<Self>> {}
            fn d() -> other::S {}
            fn e() {}
        }";
        assert_eq!(
            check(text, |function| function.returns_self()),
            [true, true, true, false, false]
        );
    }

    #[test]
    fn a_type_may_be_returned_through_an_alias_or_a_trait() {
        let text = "fn f(a: A) -> B<C> {} type D = E; impl T for S { type F = G; fn g() -> H {} }";
        let tree = SyntaxTree::parse(text).expect("the text is Rust");
        let nodes = Nodes::collect_from(&tree.file, &tree.macro_arguments);
        let types = nodes.returned_types().into_iter().filter_map(types::name);
        let names: Vec<String> = types.map(ToString::to_string).collect();
        assert_eq!(names, ["B", "C", "E", "G"]);
    }

    #[test]
    fn a_receiver_may_be_written_with_its_type() {
        let text = "impl S { fn a(&self) {} fn b(self: &mut Self) {} fn c(self) {} }";
        let is_mutable = |function: &Function<'_>| function.self_borrow() == Some(Borrow::Mutable);
        assert_eq!(check(text, is_mutable), [false, true, false]);
        assert_eq!(
            check(text, |function| function.self_borrow().is_none()),
            [false, false, true]
        );
    }
}
