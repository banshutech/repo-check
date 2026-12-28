use crate::sources::FileKind;
use crate::syntax::{ParsedFile, types};
use crate::violation::Violation;
use syn::Type;
use syn::spanned::Spanned;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let may_use_text = file.place.kind == FileKind::Other;
    let returned = file.nodes.returned_types().into_iter();
    let mut errors: Vec<&Type> = returned.filter_map(error_of).collect();
    for item in &file.nodes.impl_types {
        if item.ident == "Err" || item.ident == "Error" {
            errors.push(&item.ty);
        }
    }
    errors.retain(|error| is_nothing(error) || (is_text(error) && !may_use_text));
    errors.retain(|error| !file.is_test_code(error.span()));
    let message = "エラーの型から原因を区別できません。専用のエラー型を定義してください。";
    let violations = errors.into_iter();
    violations
        .map(|error| file.violation_at(error.span(), message))
        .collect()
}

fn error_of(ty: &Type) -> Option<&Type> {
    let arguments = types::type_arguments(ty);
    let is_result = types::is(ty, "Result") && arguments.len() == 2;
    is_result.then(|| arguments[1])
}

fn is_nothing(ty: &Type) -> bool {
    matches!(ty, Type::Tuple(tuple) if tuple.elems.is_empty())
}

fn is_text(ty: &Type) -> bool {
    if let Type::Reference(reference) = ty {
        return is_text(&reference.elem);
    }
    let is_wrapper = types::is_any(ty, &["Arc", "Box", "Cow", "Rc"]);
    let mut arguments = types::type_arguments(ty).into_iter();
    types::is_any(ty, &["String", "str"]) || (is_wrapper && arguments.any(is_text))
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn text_and_nothing_are_not_error_types() {
        let example = r"
            // file: src/lib.rs
            pub fn a() -> Result<u8, String> { f() }
            pub fn b() -> Result<u8, Cow<'static, str>> { f() }
            fn c() -> Result<u8, ()> { f() }
            fn d() -> Result<u8, String> { f() }
            pub fn e() -> Result<usize, usize> { f() }
            impl FromStr for Port { type Err = String; }
            impl TryFrom<u8> for Port { type Error = (); }
            impl Visitor for Port { fn visit(&self) -> Result<u8, ()> { f() } }
            #[cfg(test)]
            fn h() -> Result<u8, ()> { f() }
            // file: src/main.rs
            pub fn g() -> Result<u8, String> { f() }
            // file: build.rs
            fn main() -> Result<(), String> { f() }
            fn i() -> Result<u8, ()> { f() }
        ";
        let found = sample_report::places(example, "plain-error-type");
        assert_eq!(
            found,
            [
                "build.rs:2",
                "src/lib.rs:1",
                "src/lib.rs:2",
                "src/lib.rs:3",
                "src/lib.rs:4",
                "src/lib.rs:6",
                "src/lib.rs:7",
                "src/main.rs:1"
            ]
        );
    }

    #[test]
    fn a_type_that_hides_the_error_is_reported_too() {
        let code = r"
            type Outcome<T> = Result<T, String>;
            fn a() -> Result<u8, Arc<str>> { f() }
            fn b() -> Option<Result<u8, String>> { f() }
            impl Future for Task { type Output = Result<u8, String>; }
        ";
        assert_eq!(sample_report::lines(code, "plain-error-type"), [1, 2, 3, 4]);
    }

    #[test]
    fn errors_of_other_crates_may_be_handled() {
        let code = r"
            fn a(result: &Result<u8, String>) {}
            fn b() { let parsed: Result<u8, String> = other::parse(); }
            fn c() { let all = items.collect::<Result<Vec<u8>, String>>(); }
        ";
        assert_eq!(sample_report::lines(code, "plain-error-type"), [0; 0]);
    }
}
