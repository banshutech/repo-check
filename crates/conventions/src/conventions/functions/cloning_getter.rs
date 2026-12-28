use crate::syntax::{
    Borrow, Function, Owner, ParsedFile, attributes, clone_methods, tokens, types,
};
use crate::violation::Violation;

const COSTLY: &[&str] = &[
    "BTreeMap",
    "BTreeSet",
    "BinaryHeap",
    "Box",
    "CString",
    "HashMap",
    "HashSet",
    "LinkedList",
    "OsString",
    "PathBuf",
    "String",
    "Vec",
    "VecDeque",
];

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for function in file.nodes.functions_outside_trait_impls() {
        if clones_its_field(&function) && !is_for_another_language(&function) {
            let message = "getter がフィールドを複製しています。参照を返してください。";
            violations.push(file.violation_at(function.signature.ident.span(), message));
        }
    }
    violations
}

fn clones_its_field(function: &Function<'_>) -> bool {
    let returned = function.return_type().map(types::success_type);
    let is_costly = returned.is_some_and(|ty| types::is_any(ty, COSTLY));
    let body = function.only_expression().map(tokens::compact_text);
    let is_clone = body.is_some_and(|body| {
        let field = clone_methods::cloned_source(&body);
        field.is_some_and(|field| field.starts_with("self.") && !field.contains('('))
    });
    let says_so = function.name().starts_with("to_");
    function.self_borrow() == Some(Borrow::Shared) && is_costly && is_clone && !says_so
}

fn is_for_another_language(function: &Function<'_>) -> bool {
    matches!(function.owner, Owner::Type(block) if attributes::has_third_party(&block.attrs))
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn a_getter_returns_a_reference_to_its_field() {
        let code = r"
            impl S {
                fn name(&self) -> String { self.name.clone() }
                fn sender(&self) -> Sender { self.sender.clone() }
                fn to_vec(&self) -> Vec<u8> { self.bytes.clone() }
                fn path(&self) -> &Path { &self.path }
                fn nick(&self) -> Option<String> { self.nick.clone() }
                fn title(&self) -> String { self.name.clone() }
                fn id(&self) -> String { self.id.to_string() }
                fn first(&self) -> String { self.names().clone() }
                fn dir(&self) -> OsString { self.dir.clone() }
            }
            #[wasm_bindgen]
            impl S { fn name(&self) -> String { self.name.clone() } }
            #[cfg_attr(web, wasm_bindgen)]
            impl S { fn name(&self) -> String { self.name.clone() } }
        ";
        assert_eq!(sample_report::lines(code, "cloning-getter"), [2, 6, 7, 10]);
    }
}
