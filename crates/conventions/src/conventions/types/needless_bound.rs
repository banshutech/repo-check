use crate::syntax::{ParsedFile, TypeDefinition, rust_path, tokens, types};
use crate::violation::Violation;
use quote::ToTokens;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Ident, Path, TypeParamBound};

const NEEDLESS_IN_DEFINITIONS: &[&str] = &[
    "Clone",
    "Copy",
    "Debug",
    "Default",
    "Deserialize",
    "DeserializeOwned",
    "Display",
    "Eq",
    "Error",
    "Hash",
    "Ord",
    "PartialEq",
    "PartialOrd",
    "Serialize",
];

const ACCEPT_EVERY_TYPE: &[&str] = &[
    "Arc",
    "BTreeMap",
    "BTreeSet",
    "BinaryHeap",
    "Box",
    "Cell",
    "Fn",
    "FnMut",
    "FnOnce",
    "HashMap",
    "HashSet",
    "LazyLock",
    "LinkedList",
    "Mutex",
    "OnceCell",
    "OnceLock",
    "Option",
    "PhantomData",
    "Pin",
    "Rc",
    "RefCell",
    "Result",
    "RwLock",
    "Vec",
    "VecDeque",
    "Weak",
];

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for definition in file.nodes.type_definitions() {
        if file.implements(definition.name, "Drop") {
            continue;
        }
        let needed = names_passed_to_other_types(&definition);
        for parameter in definition.generics.type_params() {
            if needed.contains(&parameter.ident) {
                continue;
            }
            for bound in types::bounds_of(definition.generics, &parameter.ident) {
                if is_needless(bound) {
                    let message = "型の定義に不要なトレイト境界があります。必要な `impl` に移動してください。";
                    violations.push(file.violation_at(bound.span(), message));
                }
            }
        }
    }
    violations
}

fn is_needless(bound: &TypeParamBound) -> bool {
    let TypeParamBound::Trait(bound) = bound else {
        return false;
    };
    let mut names = NEEDLESS_IN_DEFINITIONS.iter();
    names.any(|name| rust_path::last_name_is(&bound.path, name))
}

fn names_passed_to_other_types(definition: &TypeDefinition<'_>) -> Vec<Ident> {
    let mut passed = PassedNames::default();
    for field in &definition.fields {
        passed.visit_type(&field.ty);
    }
    for bound in types::bounds(definition.generics) {
        passed.visit_type_param_bound(bound);
    }
    passed.names
}

#[derive(Default)]
struct PassedNames {
    names: Vec<Ident>,
}

impl<'ast> Visit<'ast> for PassedNames {
    fn visit_path(&mut self, path: &'ast Path) {
        let mut accepting = ACCEPT_EVERY_TYPE.iter();
        if !accepting.any(|name| rust_path::last_name_is(path, name))
            && let Some(last) = path.segments.last()
        {
            let arguments = last.arguments.to_token_stream();
            self.names.extend(tokens::idents(arguments));
        }
        visit::visit_path(self, path);
    }
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn needless_bounds_belong_to_the_impls() {
        let code = r"
            struct A<T: Clone + Send>(T);
            enum B<T> where T: fmt::Debug { X(Vec<T>) }
            struct C<T: Copy>(Result<T, u8>);
            struct D<T: Clone>(Box<dyn Fn(T)>);
            struct E<K: Eq + Hash, V>(HashMap<K, V>);
            struct F<T: Iterator>(T);
        ";
        let found = sample_report::lines(code, "needless-bound");
        assert_eq!(found, [1, 2, 3, 4, 5, 5]);
    }

    #[test]
    fn a_bound_may_be_needed_by_another_type() {
        let code = r"
            struct A<T: Clone>(Foreign<T>);
            struct B<'need, T: Clone>(&'need Foreign<T>);
            struct C<T: Clone, W: Behavior<T>>(T, W);
            struct D<T: Debug>(T);
            impl<T: Debug> Drop for D<T> { fn drop(&mut self) {} }
            struct E<T: Clone, U: Clone>(T, Foreign<U>);
        ";
        assert_eq!(sample_report::lines(code, "needless-bound"), [6]);
    }
}
