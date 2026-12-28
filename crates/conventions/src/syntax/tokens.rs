use proc_macro2::{Ident, LineColumn, Literal, Span, TokenStream, TokenTree};
use quote::ToTokens;

pub fn is_punct(token: &TokenTree, character: char) -> bool {
    matches!(token, TokenTree::Punct(punct) if punct.as_char() == character)
}

pub fn compact_text(node: &impl ToTokens) -> String {
    compact_stream_text(node.to_token_stream())
}

fn compact_stream_text(tokens: TokenStream) -> String {
    let mut text = String::new();
    let mut follows_word = false;
    for token in tokens {
        let is_word = matches!(token, TokenTree::Ident(_) | TokenTree::Literal(_));
        if follows_word && is_word {
            text.push(' ');
        }
        follows_word = is_word;
        if let TokenTree::Group(group) = &token {
            let whole = group.to_string();
            let mut ends = whole.chars();
            text.extend(ends.next());
            text.push_str(&compact_stream_text(group.stream()));
            text.extend(ends.next_back());
        } else {
            text.push_str(&token.to_string());
        }
    }
    text
}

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

pub fn literal_at(literals: &[Literal], position: LineColumn) -> Option<&Literal> {
    literals.iter().find(|literal| {
        let span = literal.span();
        (span.start()..span.end()).contains(&position)
    })
}

pub fn is_raw(literal: &Literal) -> bool {
    let text = literal.to_string();
    ["r", "br", "cr"].iter().any(|prefix| {
        let rest = text.strip_prefix(prefix);
        rest.is_some_and(|rest| rest.starts_with(['"', '#']))
    })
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
    fn compact_text_has_a_space_only_between_words() {
        assert_eq!(compact_text(&parse("&mut  self . a")), "&mut self.a");
        assert_eq!(compact_text(&parse("f( x , [ 1 ] )")), "f(x,[1])");
        assert_eq!(compact_text(&parse("x as  u8")), "x as u8");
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
    fn raw_strings_are_known_by_their_prefix() {
        let is_raw = |text: &str| literals(parse(text).to_token_stream()).iter().all(is_raw);
        assert!(is_raw("r\"a\"") && is_raw("br#\"a\"#"));
        assert!(!is_raw("\"r\"") && !is_raw("b\"a\"") && !is_raw("1"));
    }

    #[test]
    fn names_are_counted_inside_groups() {
        assert_eq!(count_ident(&parse("a(b, [a, c.a])"), "a"), 3);
        assert_eq!(count_ident(&parse("\"a\""), "a"), 0);
    }
}
