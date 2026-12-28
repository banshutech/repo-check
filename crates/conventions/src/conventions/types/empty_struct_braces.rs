use crate::syntax::ParsedFile;
use crate::violation::Violation;
use syn::Fields;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for item in &file.nodes.structs {
        let is_unit = matches!(item.fields, Fields::Unit);
        let mut data_traits = ["Serialize", "Deserialize"].iter();
        let is_data = data_traits.any(|name| file.implements(&item.ident, name));
        if item.fields.is_empty() && !is_unit && !is_data {
            let message = format!(
                "フィールドのない構造体に括弧があります。`struct {};` と書いてください。",
                item.ident
            );
            violations.push(file.violation_at(item.ident.span(), &message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn a_struct_without_fields_is_a_unit_struct() {
        let code = r"
            struct A {}
            struct B();
            struct C;
            #[derive(Serialize)]
            struct D {}
            struct E {}
            impl Serialize for E {}
        ";
        assert_eq!(sample_report::lines(code, "empty-struct-braces"), [1, 2]);
    }
}
