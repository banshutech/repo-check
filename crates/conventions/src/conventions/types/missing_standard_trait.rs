use crate::syntax::{Function, Owner, ParsedFile, types};
use crate::violation::Violation;
use syn::{Ident, Safety, Type};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for function in file.nodes.functions_outside_trait_impls() {
        if let Owner::Type(block) = function.owner
            && let Some(name) = types::name(&block.self_ty)
            && let Some(wanted) = find_standard_trait(&function)
            && is_missing(file, name, wanted)
        {
            let message = format!(
                "標準トレイト `{wanted}` と同じ働きの関数です。`{wanted}` を実装してください。"
            );
            violations.push(file.violation_at(function.signature.ident.span(), &message));
        }
    }
    violations
}

fn find_standard_trait(function: &Function<'_>) -> Option<&'static str> {
    let signature = function.signature;
    let name = function.name();
    let (wanted, may_fail) = match (name.as_str(), signature.inputs.len()) {
        ("new", 0) => ("Default", false),
        ("from", 1) => ("From", false),
        ("from_str", 1) if !borrows_for_long(function) => ("FromStr", true),
        ("try_from", 1) => ("TryFrom", true),
        _ => return None,
    };
    let returned = function.return_type()?;
    let made = if may_fail {
        types::success_type(returned)
    } else {
        returned
    };
    let is_plain = signature.asyncness.is_none() && matches!(signature.safety, Safety::Default);
    (is_plain && signature.receiver().is_none() && function.is_own_type(made)).then_some(wanted)
}

fn borrows_for_long(function: &Function<'_>) -> bool {
    let mut parameters = function.named_parameters().into_iter();
    parameters.any(|parameter| matches!(parameter.ty, Type::Reference(ty) if ty.lifetime.is_some()))
}

fn is_missing(file: &ParsedFile<'_>, name: &Ident, wanted: &str) -> bool {
    let definitions = file.nodes.type_definitions();
    let mut definitions = definitions.iter();
    let definition = definitions.find(|definition| definition.name == name);
    definition.is_some_and(|definition| !file.implements(definition.name, wanted))
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn known_methods_come_with_their_trait() {
        let code = r"
            struct A;
            impl A {
                fn new() -> Self { A }
                fn from(x: u8) -> Self { A }
                fn from_str(x: &str) -> Result<Self, E> { f() }
                fn from_parts(x: u8) -> Self { A }
                fn try_from(x: u8) -> Result<Self, E> { f() }
                fn try_from(x: &'text str) -> Option<Arc<Self>> { f() }
            }
            #[derive(Default)]
            struct B;
            impl B {
                fn new() -> Self { B }
                fn from(x: u8) -> Option<Self> { f() }
            }
            struct C;
            impl C {
                async fn new() -> Self { C }
                fn from_str(x: &'text str) -> Self { C }
            }
        ";
        assert_eq!(
            sample_report::lines(code, "missing-standard-trait"),
            [3, 4, 5, 7]
        );
    }

    #[test]
    fn the_trait_may_be_implemented_in_another_file() {
        let example = r"
            // file: src/lib.rs
            mod counter;
            mod defaults;
            // file: src/counter.rs
            pub struct Counter(u8);
            impl Counter { pub fn new() -> Self { Self(0) } }
            // file: src/defaults.rs
            use crate::counter::Counter;
            impl Default for Counter { fn default() -> Self { Self::new() } }
        ";
        let found = sample_report::places(example, "missing-standard-trait");
        assert_eq!(found, [""; 0]);
    }
}
