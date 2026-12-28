use crate::syntax::{Nodes, ParsedFile, RustPath, impls, rust_path};
use crate::violation::Violation;
use std::collections::BTreeSet;
use syn::{ItemImpl, ItemTrait, TraitItem, Type, TypeParamBound, Visibility};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let nodes = &file.nodes;
    let own_names = own_names(nodes);
    let mut violations = Vec::new();
    for item in &nodes.traits {
        let name = item.ident.to_string();
        let impls = nodes.impls.iter().copied();
        let impls: Vec<&ItemImpl> = impls
            .filter(|block| impls::implements(block, &name))
            .collect();
        let is_this_trait = |bound: &&TypeParamBound| {
            matches!(bound, TypeParamBound::Trait(bound)
                if rust_path::last_name_is(&bound.path, &name))
        };
        let is_used_as_bound = nodes.trait_bounds.iter().any(is_this_trait);
        let extends_others = !impls.is_empty()
            && impls
                .iter()
                .all(|block| !is_own(&block.self_ty, &own_names));
        let is_private = matches!(item.vis, Visibility::Inherited);
        if is_private
            && adds_methods(item)
            && extends_others
            && !is_used_as_bound
            && !name.ends_with("Ext")
        {
            let message = format!(
                "拡張トレイト `{name}` の末尾に `Ext` がありません。`{name}Ext` に変更してください。"
            );
            violations.push(file.violation_at(item.ident.span(), &message));
        }
    }
    violations
}

fn adds_methods(item: &ItemTrait) -> bool {
    let mut items = item.items.iter();
    items.any(|item| matches!(item, TraitItem::Fn(item) if item.sig.receiver().is_some()))
}

fn own_names(nodes: &Nodes<'_>) -> BTreeSet<String> {
    let definitions = nodes.type_definitions().into_iter();
    let mut names = BTreeSet::new();
    names.extend(definitions.map(|definition| definition.name.to_string()));
    names.extend(nodes.aliases.iter().map(|item| item.ident.to_string()));
    for import in nodes.imports() {
        if import.path.is_in_this_crate() {
            names.extend(import.name);
        }
    }
    names
}

fn is_own(ty: &Type, own_names: &BTreeSet<String>) -> bool {
    if let Type::Reference(reference) = ty {
        return is_own(&reference.elem, own_names);
    }
    matches!(ty, Type::Path(path) if own_names.contains(RustPath::new(&path.path).root()))
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn only_traits_that_extend_other_types_need_the_suffix() {
        let code = r#"
            use crate::Thing;
            trait Shout { fn shout(&self); }
            impl Shout for str { fn shout(&self) {} }
            trait LoudExt { fn loud(&self); }
            impl LoudExt for str { fn loud(&self) {} }
            trait Input { fn read(&self); }
            impl Input for str { fn read(&self) {} }
            fn f(input: impl Input) {}
            trait Own { fn own(&self); }
            impl Own for Thing { fn own(&self) {} }
            trait Lend { fn lend(&self); }
            impl Lend for &Thing { fn lend(&self) {} }
            pub trait Open { fn open(&self); }
            impl Open for str { fn open(&self) {} }
            pub(crate) trait Close { fn close(&self); }
            impl Close for str { fn close(&self) {} }
            mod tests { use super::Shout; fn g() { Shout::shout("a"); } }
        "#;
        assert_eq!(sample_report::lines(code, "misnamed-extension-trait"), [2]);
    }
}
