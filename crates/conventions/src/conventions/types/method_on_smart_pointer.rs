use crate::syntax::{Owner, ParsedFile, impls, types};
use crate::violation::Violation;
use syn::{Ident, ImplItem, ItemImpl};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let nodes = &file.nodes;
    let pointers = nodes.impls.iter().filter(|block| points_to_anything(block));
    let pointers: Vec<&Ident> = pointers
        .filter_map(|block| types::name(&block.self_ty))
        .collect();
    let mut violations = Vec::new();
    for function in nodes.functions() {
        if let Owner::Type(block) = function.owner
            && let Some(name) = types::name(&block.self_ty)
            && pointers.contains(&name)
            && function.signature.receiver().is_some()
        {
            let message = "スマートポインタにメソッドがあります。`self` ではなく `this` を受け取る関数に変更してください。";
            violations.push(file.violation_at(function.signature.ident.span(), message));
        }
    }
    violations
}

fn points_to_anything(block: &ItemImpl) -> bool {
    let mut target = None;
    for item in &block.items {
        if let ImplItem::Type(item) = item
            && item.ident == "Target"
        {
            target = types::name(&item.ty);
        }
    }
    let is_parameter = |target: &Ident| {
        let mut parameters = block.generics.type_params();
        parameters.any(|parameter| parameter.ident == *target)
    };
    impls::implements(block, "Deref") && target.is_some_and(is_parameter)
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn a_pointer_to_any_type_has_no_methods() {
        let code = r"
            impl<T> Deref for Ptr<T> { type Target = T; fn deref(&self) -> &T { f() } }
            impl<T> Ptr<T> {
                pub fn raw(&self) -> *const T { f() }
                pub(crate) fn weak(&self) -> *const T { f() }
                fn inner(&self) -> *const T { f() }
                pub fn peek(this: &Self) -> &T { f() }
            }
            impl Deref for Name { type Target = str; fn deref(&self) -> &str { f() } }
            impl Name { pub fn first(&self) -> u8 { f() } }
        ";
        assert_eq!(
            sample_report::lines(code, "method-on-smart-pointer"),
            [3, 4, 5]
        );
    }
}
