use crate::syntax::{ParsedFile, attributes, error_types, types};
use crate::violation::Violation;
use proc_macro2::{Ident, Span};
use syn::Type;

const COPY_TYPES: &[&str] = &[
    "io::ErrorKind",
    "net::IpAddr",
    "net::Ipv4Addr",
    "net::Ipv6Addr",
    "net::SocketAddr",
    "net::SocketAddrV4",
    "net::SocketAddrV6",
    "time::Duration",
    "time::Instant",
    "time::SystemTime",
];

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let copy_names = names_of_copy_types(file);
    let mut violations = Vec::new();
    for definition in file.nodes.type_definitions() {
        let mut fields = definition.fields.iter();
        let can_copy = fields.all(|field| is_copy(&field.ty, &copy_names));
        let may_stay = file.implements(definition.name, "Copy")
            || file.implements(definition.name, "Drop")
            || attributes::contains(definition.attributes, "non_exhaustive");
        if error_types::is_error_type(file, &definition) && can_copy && !may_stay {
            let name = definition.name;
            let message = format!(
                "`{name}` は `Copy` にできます。`Clone` と `Copy` を derive してください。"
            );
            violations.push(file.violation_at(name.span(), &message));
        }
    }
    violations
}

fn names_of_copy_types(file: &ParsedFile<'_>) -> Vec<String> {
    let is_own_copy = |name: &str| file.implements(&Ident::new(name, Span::call_site()), "Copy");
    let mut names = vec!["Option".to_owned()];
    names.extend(types::PRIMITIVES.iter().map(ToString::to_string));
    for import in file.nodes.imports() {
        let path = import.path.inside_standard_library();
        let is_standard = path.is_some_and(|path| COPY_TYPES.contains(&path.as_str()));
        let is_own = import.path.is_in_this_crate() && is_own_copy(import.path.last());
        if is_standard || is_own {
            names.extend(import.name);
        }
    }
    for definition in file.nodes.type_definitions() {
        if file.implements(definition.name, "Copy") {
            names.push(definition.name.to_string());
        }
    }
    names
}

fn is_copy(ty: &Type, copy_names: &[String]) -> bool {
    if let Type::Reference(reference) = ty {
        reference.mutability.is_none()
    } else if let Type::Array(array) = ty {
        is_copy(&array.elem, copy_names)
    } else if let Type::Tuple(tuple) = ty {
        tuple.elems.iter().all(|ty| is_copy(ty, copy_names))
    } else {
        let name = types::local_name(ty).map(ToString::to_string);
        let mut arguments = types::type_arguments(ty).into_iter();
        name.is_some_and(|name| copy_names.contains(&name))
            && arguments.all(|ty| is_copy(ty, copy_names))
    }
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn small_errors_are_copy() {
        let code = r"
            enum AError { Missing, Wrong(u8), At { line: usize, name: &'static str } }
            enum BError { Missing(String) }
            #[derive(Clone, Copy)]
            struct CError;
            struct DError([u8; 2]);
            impl Drop for DError { fn drop(&mut self) {} }
            #[non_exhaustive]
            enum EError { Missing }
        ";
        assert_eq!(sample_report::lines(code, "missing-error-copy"), [1]);
    }

    #[test]
    fn a_field_may_have_a_copy_type_with_a_name() {
        let code = r"
            use std::io::ErrorKind;
            use std::time::Duration;
            use other::Instant;
            #[derive(Clone, Copy)]
            enum Step { Read, Write }
            #[derive(Clone, Copy)]
            struct Pair<T>(T);
            struct AError { step: Step, kind: Option<ErrorKind>, time: Duration }
            struct BError { pair: Pair<String> }
            struct CError { time: Instant }
        ";
        assert_eq!(sample_report::lines(code, "missing-error-copy"), [8]);
    }

    #[test]
    fn a_field_may_have_a_copy_type_of_another_file() {
        let files = r"
            // file: src/lib.rs
            mod kind;
            mod place;
            // file: src/kind.rs
            #[derive(Clone, Copy)]
            pub enum Kind { A }
            // file: src/place.rs
            use crate::kind::Kind;
            #[derive(Debug, thiserror::Error)]
            pub struct PlaceError { kind: Kind }
        ";
        assert_eq!(sample_report::lines(files, "missing-error-copy"), [3]);
    }
}
