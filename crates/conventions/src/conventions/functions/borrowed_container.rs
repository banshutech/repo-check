use crate::syntax::{ParsedFile, types};
use crate::violation::Violation;
use syn::Type;
use syn::spanned::Spanned;

const CONTAINERS: &[&str] = &["Box", "CString", "OsString", "PathBuf", "String", "Vec"];

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for function in file.nodes.functions_outside_trait_impls() {
        for parameter in function.typed_parameters() {
            let ty = &*parameter.ty;
            let optional = types::type_arguments(ty).first().copied();
            let is_optional = types::is(ty, "Option")
                && optional.is_some_and(|inner| is_borrowed(inner, CONTAINERS));
            if is_optional || is_borrowed(ty, &["CString", "OsString"]) {
                let message = "コンテナへの参照を受け取っています。`&str` や `&Path` のような、中身への参照を受け取ってください。";
                violations.push(file.violation_at(ty.span(), message));
            }
        }
    }
    violations
}

fn is_borrowed(ty: &Type, containers: &[&str]) -> bool {
    matches!(ty, Type::Reference(reference)
        if reference.mutability.is_none() && types::is_any(&reference.elem, containers))
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn borrows_the_data_and_not_its_container() {
        let code = r"
            fn a(x: Option<&String>) {}
            fn b(x: &OsString) {}
            fn c(x: Option<&str>, y: Option<&mut Vec<u8>>, z: &Rc<u8>) {}
            impl T for S { fn d(x: Option<&Vec<u8>>) {} }
        ";
        assert_eq!(sample_report::lines(code, "borrowed-container"), [1, 2]);
    }
}
