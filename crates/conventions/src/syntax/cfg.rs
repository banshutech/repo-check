use super::{attributes, tokens};
use proc_macro2::{Span, TokenStream, TokenTree};
use repository::test_names;

pub struct Condition {
    pub text: String,
    pub span: Span,
    operator: Option<String>,
    operands: Vec<Condition>,
}

impl Condition {
    pub fn self_and_nested(&self) -> Vec<&Self> {
        let inner = self.operands.iter().flat_map(Self::self_and_nested);
        [self].into_iter().chain(inner).collect()
    }

    pub fn is_never_true(&self) -> bool {
        match self.operator.as_deref() {
            Some("all") => self.operands.iter().any(Self::is_never_true),
            Some("any") => self.operands.iter().all(Self::is_never_true),
            Some("not") => self.operands.iter().any(Self::is_always_true),
            _ => self.text == "false",
        }
    }

    fn is_always_true(&self) -> bool {
        match self.operator.as_deref() {
            Some("all") => self.operands.iter().all(Self::is_always_true),
            Some("any") => self.operands.iter().any(Self::is_always_true),
            Some("not") => self.operands.iter().any(Self::is_never_true),
            _ => self.text == "true",
        }
    }

    pub fn holds_only_in_tests(&self) -> bool {
        match self.operator.as_deref() {
            Some("all") => self.operands.iter().any(Self::holds_only_in_tests),
            Some("any") => {
                !self.operands.is_empty() && self.operands.iter().all(Self::holds_only_in_tests)
            }
            Some(_) => false,
            None => match self.text.strip_prefix("feature=") {
                Some(feature) => test_names::is_test_feature(feature.trim_matches('"')),
                None => self.text == "test",
            },
        }
    }
}

pub fn find_conditions(tokens: TokenStream) -> Vec<Condition> {
    let mut found = Vec::new();
    for attribute in attributes::list_in_tokens(tokens.clone()) {
        let tokens: Vec<TokenTree> = attribute.tokens.into_iter().collect();
        found.extend(conditions_in_attribute(&tokens));
    }
    for window in tokens::flatten(tokens).windows(3) {
        if let [TokenTree::Ident(name), mark, TokenTree::Group(group)] = window
            && name == "cfg"
            && tokens::is_punct(mark, '!')
        {
            found.extend(parse_conditions(group.stream()));
        }
    }
    found
}

fn conditions_in_attribute(attribute: &[TokenTree]) -> Vec<Condition> {
    let [TokenTree::Ident(name), TokenTree::Group(arguments)] = attribute else {
        return Vec::new();
    };
    if name == "cfg" {
        return parse_conditions(arguments.stream());
    }
    let mut found = Vec::new();
    if name == "cfg_attr" {
        let arguments: Vec<TokenTree> = arguments.stream().into_iter().collect();
        let mut parts = arguments.split(|token| tokens::is_punct(token, ','));
        found.extend(parts.next().and_then(parse_condition));
        found.extend(parts.flat_map(conditions_in_attribute));
    }
    found
}

pub fn parse_conditions(tokens: TokenStream) -> Vec<Condition> {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    let parts = tokens.split(|token| tokens::is_punct(token, ','));
    parts.filter_map(parse_condition).collect()
}

fn parse_condition(tokens: &[TokenTree]) -> Option<Condition> {
    let operator = match tokens {
        [TokenTree::Ident(operator), TokenTree::Group(_)] => Some(operator.to_string()),
        _ => None,
    };
    let operands = tokens.iter().flat_map(|token| match token {
        TokenTree::Group(group) => parse_conditions(group.stream()),
        TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => Vec::new(),
    });
    Some(Condition {
        text: tokens.iter().map(tokens::compact_text).collect(),
        span: tokens.first()?.span(),
        operator,
        operands: operands.collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn condition(text: &str) -> Condition {
        let tokens: TokenStream = text.parse().expect("the text has tokens");
        let condition = parse_conditions(tokens).pop();
        condition.expect("the text is a condition")
    }

    #[test]
    fn finds_every_kind_of_cfg() {
        let code = r#"
            #[cfg(unix)]
            fn a() {}
            #[cfg_attr(feature = "x", derive(Debug))]
            struct S;
            fn b() { if cfg!(test) {} }
            macro_rules! m { () => { #[cfg(windows)] fn c() {} } }
        "#;
        let conditions = find_conditions(code.parse().expect("the code has tokens"));
        let texts: Vec<&str> = conditions.iter().map(|found| found.text.as_str()).collect();
        assert_eq!(texts, ["unix", "feature=\"x\"", "windows", "test"]);
    }

    #[test]
    fn attributes_in_cfg_attr_are_searched_too() {
        let code = "#![cfg_attr(unix, cfg(a), cfg_attr(b, cfg(c)))]";
        let conditions = find_conditions(code.parse().expect("the code has tokens"));
        let texts: Vec<&str> = conditions.iter().map(|found| found.text.as_str()).collect();
        assert_eq!(texts, ["unix", "a", "b", "c"]);
    }

    #[test]
    fn other_things_named_cfg_are_not_conditions() {
        for code in [
            "command.cfg(false)",
            "let cfg = (false, 1);",
            "Options { cfg: [false] }",
            "f(cfg(false))",
        ] {
            let conditions = find_conditions(code.parse().expect("the code has tokens"));
            assert!(conditions.is_empty(), "{code}");
        }
    }

    #[test]
    fn knows_which_conditions_are_never_true() {
        for text in [
            "false",
            "any()",
            "any(false, any())",
            "all(unix, false)",
            "all(any(), unix)",
            "not(true)",
            "not(all())",
            "not(any(unix, not(false)))",
        ] {
            assert!(condition(text).is_never_true(), "{text}");
        }
        for text in [
            "unix",
            "true",
            "all()",
            "any(unix, false)",
            "not(unix)",
            "not(any())",
        ] {
            assert!(!condition(text).is_never_true(), "{text}");
        }
    }

    #[test]
    fn knows_which_conditions_hold_only_in_tests() {
        let holds = |text: &str| condition(text).holds_only_in_tests();
        for text in [
            "test",
            "feature = \"slow-test\"",
            "all(unix, test)",
            "any(test, feature = \"slow-test\")",
        ] {
            assert!(holds(text), "{text}");
        }
        for text in [
            "unix",
            "feature = \"std\"",
            "target = \"slow-test\"",
            "all(unix)",
            "any(test, unix)",
            "any()",
            "not(test)",
        ] {
            assert!(!holds(text), "{text}");
        }
    }
}
