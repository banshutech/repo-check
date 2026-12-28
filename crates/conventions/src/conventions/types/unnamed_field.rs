use crate::syntax::{ParsedFile, types};
use crate::violation::Violation;
use syn::spanned::Spanned;
use syn::{Fields, Type};

const MESSAGE: &str = "複数の値に名前がありません。名前付きのフィールドに分けてください。";

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let nodes = &file.nodes;
    let mut lists: Vec<&Fields> = nodes.structs.iter().map(|item| &item.fields).collect();
    for item in &nodes.enums {
        lists.extend(item.variants.iter().map(|variant| &variant.fields));
    }
    let mut violations = Vec::new();
    for fields in lists {
        let values = fields.iter().filter(|field| !is_marker(&field.ty));
        if matches!(fields, Fields::Unnamed(_)) && values.count() > 1 {
            violations.push(file.violation_at(fields.span(), MESSAGE));
        }
        for field in fields {
            if holds_tuple(&field.ty) {
                violations.push(file.violation_at(field.ty.span(), MESSAGE));
            }
        }
    }
    for alias in &nodes.aliases {
        if holds_tuple(&alias.ty) {
            violations.push(file.violation_at(alias.ty.span(), MESSAGE));
        }
    }
    violations
}

fn is_marker(ty: &Type) -> bool {
    types::is(ty, "PhantomData")
}

fn holds_tuple(ty: &Type) -> bool {
    if let Type::Tuple(tuple) = ty {
        tuple.elems.len() > 1
    } else if let Type::Array(array) = ty {
        holds_tuple(&array.elem)
    } else if let Type::Slice(slice) = ty {
        holds_tuple(&slice.elem)
    } else if let Type::Reference(reference) = ty {
        holds_tuple(&reference.elem)
    } else {
        let mut arguments = types::type_arguments(ty).into_iter();
        !is_marker(ty) && arguments.any(holds_tuple)
    }
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn two_values_need_names() {
        let code = r"
            struct Range(u32, u32);
            struct Meters(f64);
            struct Id(u32, PhantomData<u8>);
            struct Pixel(u8, u8, PhantomData<u8>);
            enum Shape { Line(u8, u8), Dot(u8), Box { size: u8 } }
            struct Port {
                ends: (u8, u16),
                list: Vec<(u8, u16)>,
                marker: PhantomData<(u8, u16)>,
                nothing: (),
                one: (u8,),
            }
            type Pair = (u8, u8);
        ";
        assert_eq!(
            sample_report::lines(code, "unnamed-field"),
            [1, 4, 5, 7, 8, 13]
        );
    }
}
