use crate::sources::FileKind;
use crate::syntax::{ParsedFile, rust_path, types};
use crate::violation::Violation;
use syn::TypeParamBound;
use syn::spanned::Spanned;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    if file.place.kind != FileKind::Binary {
        return Vec::new();
    }
    let mut violations = Vec::new();
    for function in file.nodes.functions_outside_trait_impls() {
        for parameter in function.typed_parameters() {
            let mut bounds = function.bounds_of(types::success_type(&parameter.ty));
            bounds.retain(|bound| is_into(bound));
            for bound in bounds {
                let message = "引数の型が `Into` です。変換後の型で受け取ってください。";
                violations.push(file.violation_at(bound.span(), message));
            }
        }
    }
    violations
}

fn is_into(bound: &TypeParamBound) -> bool {
    matches!(bound, TypeParamBound::Trait(bound) if rust_path::last_name_is(&bound.path, "Into"))
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn only_applications_are_checked() {
        let example = r"
            // file: src/lib.rs
            pub fn a(x: impl Into<String>) {}
            // file: src/main.rs
            fn b(x: impl Into<String>) {}
            fn c<T: Into<String>>(x: T) {}
            fn d<T>(x: T) where T: Into<String> {}
            fn e(x: impl AsRef<str>) {}
            fn f(x: Option<impl Into<String>>) {}
            fn g<T: Into<f64>>(x: &[T]) {}
            fn h<T: Into<String>>() {}
        ";
        let found = sample_report::places(example, "into-parameter");
        let expected = [
            "src/main.rs:1",
            "src/main.rs:2",
            "src/main.rs:3",
            "src/main.rs:5",
        ];
        assert_eq!(found, expected);
    }
}
