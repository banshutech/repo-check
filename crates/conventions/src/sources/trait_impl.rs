use crate::syntax::{Nodes, attributes, types};
use syn::{Ident, Path};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraitImpl {
    pub type_name: String,
    pub trait_name: String,
    pub is_beside_type: bool,
}

impl TraitImpl {
    pub fn list_in(nodes: &Nodes<'_>) -> Vec<Self> {
        let definitions = nodes.type_definitions();
        let mut found = Vec::new();
        for definition in &definitions {
            for path in attributes::derived_traits(definition.attributes) {
                found.extend(Self::new(definition.name, &path, true));
            }
        }
        for block in &nodes.impls {
            if let Some((path, _)) = &block.trait_
                && let Some(name) = types::name(&block.self_ty)
            {
                let mut definitions = definitions.iter();
                let is_beside_type = definitions.any(|definition| definition.name == name);
                found.extend(Self::new(name, path, is_beside_type));
            }
        }
        found
    }

    fn new(type_name: &Ident, path: &Path, is_beside_type: bool) -> Option<Self> {
        Some(Self {
            type_name: type_name.to_string(),
            trait_name: path.segments.last()?.ident.to_string(),
            is_beside_type,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trait_may_be_derived_or_written_by_hand() {
        let text =
            "#[derive(Clone, fmt::Debug)] struct A; enum B {} impl io::Read for B {} impl B {}";
        let file = syn::parse_file(text).expect("the text is Rust");
        let impls = TraitImpl::list_in(&Nodes::collect_from(&file, &[])).into_iter();
        let impls = impls.map(|found| format!("{} {}", found.type_name, found.trait_name));
        let impls: Vec<String> = impls.collect();
        assert_eq!(impls, ["A Clone", "A Debug", "B Read"]);
    }
}
