use crate::syntax::{ParsedFile, attributes, tokens};
use crate::violation::Violation;
use proc_macro2::{Delimiter, Span, TokenStream, TokenTree};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for item in &file.nodes.macro_items {
        if !attributes::contains(&item.attrs, "macro_export") {
            continue;
        }
        for arm in parse_arms(&item.mac.tokens) {
            let takes_attributes = arm.matcher.contains("#[$");
            let takes_visibility = arm.matcher.contains(":vis");
            if makes_a_named_type(&arm.body) && !(takes_attributes && takes_visibility) {
                let message = "利用者が属性と可視性を指定できません。`$(#[$meta:meta])*` と `$vis:vis` を受け取ってください。";
                violations.push(file.violation_at(arm.span, message));
            }
        }
    }
    violations
}

struct Arm {
    matcher: String,
    body: TokenStream,
    span: Span,
}

fn parse_arms(tokens: &TokenStream) -> Vec<Arm> {
    let tokens: Vec<TokenTree> = tokens.clone().into_iter().collect();
    let mut found = Vec::new();
    for window in tokens.windows(4) {
        if let [
            TokenTree::Group(matcher),
            first,
            second,
            TokenTree::Group(body),
        ] = window
            && tokens::is_punct(first, '=')
            && tokens::is_punct(second, '>')
            && !matcher.stream().to_string().starts_with('@')
        {
            found.push(Arm {
                matcher: tokens::compact_text(matcher),
                body: body.stream(),
                span: matcher.span(),
            });
        }
    }
    found
}

fn makes_a_named_type(body: &TokenStream) -> bool {
    let tokens: Vec<TokenTree> = body.clone().into_iter().collect();
    let is_keyword = |token: &TokenTree| {
        matches!(token, TokenTree::Ident(name)
            if ["struct", "enum", "union"].iter().any(|keyword| name == keyword))
    };
    let mut pairs = tokens.windows(2);
    let names_a_type = pairs.any(|pair| is_keyword(&pair[0]) && tokens::is_punct(&pair[1], '$'));
    let mut repeated = tokens.iter().filter_map(|token| match token {
        TokenTree::Group(group) if group.delimiter() == Delimiter::Parenthesis => Some(group),
        TokenTree::Group(_) | TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => {
            None
        }
    });
    names_a_type || repeated.any(|group| makes_a_named_type(&group.stream()))
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn an_exported_macro_takes_attributes_and_visibility() {
        let code = r"
            #[macro_export]
            macro_rules! a {
                ($name:ident) => { pub struct $name; };
                ($(#[$meta:meta])* $vis:vis $name:ident) => { $(#[$meta])* $vis struct $name; };
                (@inner $name:ident) => { struct $name; };
                ($($name:ident)*) => { $(struct $name;)* };
                ($value:expr) => { $value };
            }
            #[macro_export]
            macro_rules! c {
                ($(#[$($meta:tt)*])* $vis:vis $name:ident) => { $(#[$($meta)*])* $vis enum $name {} };
                ($(#[doc = $doc:expr])* $vis:vis $name:ident) => { $vis struct $name; };
            }
            macro_rules! b { ($name:ident) => { struct $name; }; }
        ";
        assert_eq!(
            sample_report::lines(code, "macro-without-visibility"),
            [3, 6, 12]
        );
    }
}
