use super::rust_path;
use proc_macro2::{Span, TokenStream, TokenTree};
use syn::parse::ParseStream;
use syn::punctuated::Punctuated;
use syn::{Attribute, Meta, Path, Token};

pub struct TokenAttribute {
    pub span: Span,
    pub tokens: TokenStream,
}

pub struct ExpandedAttribute {
    pub span: Span,
    pub meta: Meta,
}

pub fn expand_in_tokens(tokens: TokenStream) -> Vec<ExpandedAttribute> {
    let mut found = Vec::new();
    for TokenAttribute { span, tokens } in list_in_tokens(tokens) {
        let metas = syn::parse2::<Meta>(tokens).map(|meta| expand_cfg_attr(&meta));
        let metas = metas.into_iter().flatten();
        found.extend(metas.map(|meta| ExpandedAttribute { span, meta }));
    }
    found
}

pub fn list_in_tokens(tokens: TokenStream) -> Vec<TokenAttribute> {
    let mut found = Vec::new();
    let mut pound = None;
    for token in tokens {
        match token {
            TokenTree::Punct(punct) if punct.as_char() == '#' => pound = Some(punct.span()),
            TokenTree::Punct(punct) if punct.as_char() == '!' => {}
            TokenTree::Group(group) => {
                if let Some(span) = pound.take() {
                    let tokens = group.stream();
                    found.push(TokenAttribute { span, tokens });
                }
                found.extend(list_in_tokens(group.stream()));
            }
            TokenTree::Punct(_) | TokenTree::Ident(_) | TokenTree::Literal(_) => pound = None,
        }
    }
    found
}

fn expand_cfg_attr(meta: &Meta) -> Vec<Meta> {
    match meta {
        Meta::List(list) if rust_path::path_is(&list.path, "cfg_attr") => {
            let metas = list.parse_args_with(after_condition);
            let metas = metas.into_iter().flatten();
            metas.flat_map(|meta| expand_cfg_attr(&meta)).collect()
        }
        Meta::Path(_) | Meta::List(_) | Meta::NameValue(_) => vec![meta.clone()],
    }
}

fn after_condition(input: ParseStream<'_>) -> syn::Result<Punctuated<Meta, Token![,]>> {
    while !input.peek(Token![,]) {
        input.parse::<TokenTree>()?;
    }
    input.parse::<Token![,]>()?;
    Punctuated::parse_terminated(input)
}

pub fn expand(attributes: &[Attribute]) -> Vec<Meta> {
    let metas = attributes.iter().map(|attribute| &attribute.meta);
    metas.flat_map(expand_cfg_attr).collect()
}

pub fn contains(attributes: &[Attribute], name: &str) -> bool {
    expand(attributes)
        .iter()
        .any(|meta| rust_path::path_is(meta.path(), name))
}

pub fn has_third_party(attributes: &[Attribute]) -> bool {
    let built_in = [
        "allow",
        "automatically_derived",
        "cfg",
        "deny",
        "deprecated",
        "doc",
        "expect",
        "forbid",
        "macro_use",
        "no_implicit_prelude",
        "path",
        "rustfmt::skip",
        "warn",
    ];
    let is_built_in = |meta: &Meta| {
        built_in
            .iter()
            .any(|name| rust_path::path_is(meta.path(), name))
    };
    !expand(attributes).iter().all(is_built_in)
}

pub fn derived_traits(attributes: &[Attribute]) -> Vec<Path> {
    let mut found = Vec::new();
    for meta in expand(attributes) {
        if let Meta::List(list) = meta
            && rust_path::path_is(&list.path, "derive")
        {
            let paths = list.parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated);
            found.extend(paths.into_iter().flatten());
        }
    }
    found
}

pub fn derives_any(attributes: &[Attribute], wanted: &[&str]) -> bool {
    let derives = derived_traits(attributes);
    let is_derived = |name: &&str| {
        derives
            .iter()
            .any(|path| rust_path::last_name_is(path, name))
    };
    wanted.iter().any(is_derived)
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::ItemStruct;

    fn attributes(text: &str) -> Vec<Attribute> {
        let item: ItemStruct = syn::parse_str(text).expect("the text is a struct");
        item.attrs
    }

    #[test]
    fn conditions_do_not_hide_an_attribute() {
        let attributes =
            attributes("#[cfg_attr(a, cfg_attr(b, must_use), derive(x::Y))] struct S;");
        assert!(contains(&attributes, "must_use") && !contains(&attributes, "cfg_attr"));
        assert!(derives_any(&attributes, &["X", "Y"]) && !derives_any(&attributes, &["x"]));
    }

    #[test]
    fn attributes_of_other_crates_are_foreign() {
        assert!(has_third_party(&attributes("#[wasm_bindgen] struct S;")));
        assert!(!has_third_party(&attributes(
            "#[cfg(unix)] #[deprecated] #[rustfmt::skip] struct S;"
        )));
        assert!(has_third_party(&attributes(
            "#[cfg_attr(unix, wasm_bindgen)] struct S;"
        )));
        assert!(!has_third_party(&attributes(
            "#[cfg_attr(unix, deprecated)] struct S;"
        )));
    }
}
