use super::Nodes;
use proc_macro2::Ident;
use syn::visit::Visit;
use syn::{
    GenericArgument, Generics, PathArguments, ReturnType, Type, TypeParamBound, TypePath,
    WherePredicate,
};

pub const PRIMITIVES: &[&str] = &[
    "bool", "char", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32",
    "u64", "u128", "usize",
];

pub fn name(ty: &Type) -> Option<&Ident> {
    let path = plain_path(ty)?;
    path.path.segments.last().map(|segment| &segment.ident)
}

fn plain_path(ty: &Type) -> Option<&TypePath> {
    if let Type::Path(path) = ty
        && path.qself.is_none()
    {
        return Some(path);
    }
    None
}

pub fn local_name(ty: &Type) -> Option<&Ident> {
    let path = plain_path(ty)?;
    let is_local = path.path.segments.len() == 1;
    is_local.then(|| name(ty)).flatten()
}

pub fn is(ty: &Type, wanted: &str) -> bool {
    name(ty).is_some_and(|name| name == wanted)
}

pub fn is_any(ty: &Type, wanted: &[&str]) -> bool {
    wanted.iter().any(|wanted| is(ty, wanted))
}

pub fn type_arguments(ty: &Type) -> Vec<&Type> {
    let last = plain_path(ty).and_then(|path| path.path.segments.last());
    let Some(PathArguments::AngleBracketed(list)) = last.map(|segment| &segment.arguments) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for argument in &list.args {
        if let GenericArgument::Type(ty) = argument {
            found.push(ty);
        }
    }
    found
}

pub fn with_nested_types(ty: &Type) -> Vec<&Type> {
    let mut nodes = Nodes::default();
    nodes.visit_type(ty);
    nodes.types
}

pub fn return_type(output: &ReturnType) -> Option<&Type> {
    match output {
        ReturnType::Type(_, ty) => Some(ty),
        ReturnType::Default => None,
    }
}

pub fn success_type(ty: &Type) -> &Type {
    let is_wrapper = is_result(ty) || is(ty, "Option");
    match type_arguments(ty).first() {
        Some(inner) if is_wrapper => inner,
        _ => ty,
    }
}

pub fn constructed_type(ty: &Type) -> &Type {
    let ty = success_type(ty);
    match type_arguments(ty).first() {
        Some(inner) if is_any(ty, &["Arc", "Box", "Rc"]) => inner,
        _ => ty,
    }
}

pub fn is_result(ty: &Type) -> bool {
    let is_alias = name(ty).is_some_and(|name| name.to_string().ends_with("Result"));
    is(ty, "Result") || (is_alias && !type_arguments(ty).is_empty())
}

pub fn bounds(generics: &Generics) -> Vec<&TypeParamBound> {
    let names = generics.type_params().map(|parameter| &parameter.ident);
    names.flat_map(|name| bounds_of(generics, name)).collect()
}

pub fn bounds_of<'ast>(generics: &'ast Generics, wanted: &Ident) -> Vec<&'ast TypeParamBound> {
    let mut found = Vec::new();
    for parameter in generics.type_params() {
        if parameter.ident == *wanted {
            found.extend(&parameter.bounds);
        }
    }
    if let Some(clause) = &generics.where_clause {
        for predicate in &clause.predicates {
            if let WherePredicate::Type(predicate) = predicate
                && name(&predicate.bounded_ty) == Some(wanted)
            {
                found.extend(&predicate.bounds);
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_made_type_is_inside_results_and_pointers() {
        let made_name = |text: &str| {
            let ty: Type = syn::parse_str(text).expect("the text is a type");
            name(constructed_type(&ty)).map(ToString::to_string)
        };
        assert_eq!(made_name("Result<Box<A>, E>").as_deref(), Some("A"));
        assert_eq!(made_name("IoResult<A>").as_deref(), Some("A"));
        assert_eq!(made_name("Vec<A>").as_deref(), Some("Vec"));
    }

    #[test]
    fn an_associated_type_has_no_name() {
        let name_of = |text: &str| {
            let ty: Type = syn::parse_str(text).expect("the text is a type");
            name(&ty).map(ToString::to_string)
        };
        assert_eq!(name_of("a::B<C>").as_deref(), Some("B"));
        assert_eq!(name_of("<A as B>::C"), None);
    }
}
