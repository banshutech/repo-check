use proc_macro2::{Ident, Literal, Span, TokenStream, TokenTree};
use quote::ToTokens;

pub fn flatten(tokens: TokenStream) -> Vec<TokenTree> {
    let mut found = Vec::new();
    for token in tokens {
        found.push(token.clone());
        if let TokenTree::Group(group) = token {
            found.extend(flatten(group.stream()));
        }
    }
    found
}

pub fn idents(tokens: TokenStream) -> Vec<Ident> {
    let tokens = flatten(tokens).into_iter();
    let idents = tokens.filter_map(|token| match token {
        TokenTree::Ident(ident) => Some(ident),
        TokenTree::Group(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => None,
    });
    idents.collect()
}

pub fn literals(tokens: TokenStream) -> Vec<Literal> {
    let tokens = flatten(tokens).into_iter();
    let literals = tokens.filter_map(|token| match token {
        TokenTree::Literal(literal) => Some(literal),
        TokenTree::Group(_) | TokenTree::Punct(_) | TokenTree::Ident(_) => None,
    });
    literals
        .filter(|literal| !is_doc_comment(literal.span()))
        .collect()
}

pub fn is_doc_comment(span: Span) -> bool {
    let text = span.source_text();
    text.is_some_and(|text| text.starts_with('/'))
}

pub fn count_ident(node: &impl ToTokens, name: &str) -> usize {
    let idents = idents(node.to_token_stream());
    idents.iter().filter(|ident| *ident == name).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::{Expr, File};

    fn parse(text: &str) -> Expr {
        syn::parse_str(text).expect("the text is an expression")
    }

    #[test]
    fn a_doc_comment_is_not_a_literal() {
        let file: File = syn::parse_str("/// a\n#[doc = \"b\"]\nstruct S;").expect("it is Rust");
        let found: Vec<String> = literals(file.to_token_stream())
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(found, ["\"b\""]);
    }

    #[test]
    fn names_are_counted_inside_groups() {
        assert_eq!(count_ident(&parse("a(b, [a, c.a])"), "a"), 3);
        assert_eq!(count_ident(&parse("\"a\""), "a"), 0);
    }
}
