use crate::sources::FileKind;
use crate::syntax::{ParsedFile, RustPath, error_types, types};
use crate::violation::Violation;
use syn::spanned::Spanned;
use syn::{Type, TypeParamBound};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    if file.place.kind != FileKind::Library {
        return Vec::new();
    }
    let mut types = file.nodes.returned_types();
    types.retain(|ty| !file.is_test_code(ty.span()));
    for definition in file.nodes.type_definitions() {
        if error_types::is_error_type(file, &definition) {
            let fields = definition.fields.iter();
            types.extend(fields.flat_map(|field| types::with_nested_types(&field.ty)));
        }
    }
    let mut violations = Vec::new();
    for argument in types.into_iter().flat_map(types::type_arguments) {
        if is_unsendable_error(argument) {
            let message = "`dyn Error` はスレッド間で渡せません。`dyn Error + Send + Sync` に変更してください。";
            violations.push(file.violation_at(argument.span(), message));
        }
    }
    violations
}

fn is_unsendable_error(ty: &Type) -> bool {
    let Type::TraitObject(object) = ty else {
        return false;
    };
    let mut names = Vec::new();
    for bound in &object.bounds {
        if let TypeParamBound::Trait(bound) = bound {
            names.push(RustPath::new(&bound.path).last().to_owned());
        }
    }
    let has = |name: &str| names.iter().any(|bound| bound == name);
    has("Error") && !(has("Send") && has("Sync"))
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn errors_of_a_library_cross_threads() {
        let code = r"
            pub fn a() -> Result<u8, Box<dyn Error>> { f() }
            pub fn b() -> Result<u8, Box<dyn Error + Send + Sync>> { f() }
            fn c() -> Result<u8, Box<dyn Error>> { f() }
            pub fn d() -> Box<dyn Iterator<Item = Result<u8, Error>>> { f() }
            pub fn e(x: &(dyn Error + 'static)) -> &(dyn Error + 'static) { x }
            struct LoadError { source: Box<dyn Error> }
            type BoxError = Box<dyn Error>;
            impl TryFrom<u8> for Port { type Error = Box<dyn Error>; }
            #[cfg(test)]
            fn f() -> Result<u8, Box<dyn Error>> { f() }
        ";
        let found = sample_report::lines(code, "unsendable-error");
        assert_eq!(found, [1, 3, 6, 7, 8]);
    }
}
