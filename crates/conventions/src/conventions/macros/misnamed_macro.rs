use crate::syntax::{ParsedFile, attributes, names, rust_path};
use crate::violation::Violation;
use proc_macro2::TokenTree;
use syn::Meta;
use syn::ext::IdentExt;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let nodes = &file.nodes;
    let mut snake_case_names = Vec::new();
    snake_case_names.extend(
        nodes
            .macro_items
            .iter()
            .filter_map(|item| item.ident.as_ref()),
    );
    for function in &nodes.free_functions {
        let is_macro = |name: &&str| attributes::contains(&function.attrs, name);
        if ["proc_macro", "proc_macro_attribute"].iter().any(is_macro) {
            snake_case_names.push(&function.sig.ident);
        }
    }
    let mut violations = Vec::new();
    for name in snake_case_names {
        if !names::is_snake_case(name.unraw().to_string().trim_start_matches('_')) {
            let message =
                format!("マクロ名 `{name}` が snake_case ではありません。変更してください。");
            violations.push(file.violation_at(name.span(), &message));
        }
    }
    for attribute in file.expanded_attributes {
        if let Meta::List(list) = &attribute.meta
            && rust_path::path_is(&list.path, "proc_macro_derive")
            && let Some(TokenTree::Ident(name)) = list.tokens.clone().into_iter().next()
            && !names::is_pascal_case(name.to_string().trim_start_matches('_'))
        {
            let message = format!(
                "derive マクロ名 `{name}` が PascalCase ではありません。変更してください。"
            );
            violations.push(file.violation_at(name.span(), &message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn each_kind_of_macro_has_its_case() {
        let code = r"
            macro_rules! makePair { () => {}; }
            macro_rules! __make_pair { () => {}; }
            #[proc_macro]
            pub fn Make(input: TokenStream) -> TokenStream { input }
            #[proc_macro_derive(make_it, attributes(make))]
            pub fn derive(input: TokenStream) -> TokenStream { input }
            #[proc_macro_derive(MakeIt)]
            pub fn derive_it(input: TokenStream) -> TokenStream { input }
        ";
        assert_eq!(sample_report::lines(code, "misnamed-macro"), [1, 4, 5]);
    }
}
