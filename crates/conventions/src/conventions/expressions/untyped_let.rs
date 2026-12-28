use crate::syntax::{ParsedFile, RustPath, tokens, types};
use crate::violation::Violation;
use syn::spanned::Spanned;
use syn::{Expr, Pat, PatType, Type};

const GENERIC_RESULTS: &[&str] = &[
    "collect",
    "into",
    "parse",
    "partition",
    "product",
    "sum",
    "try_into",
    "unzip",
];

const TYPE_PRESERVING: &[&str] = &[
    "context",
    "expect",
    "inspect_err",
    "map_err",
    "ok",
    "ok_or",
    "ok_or_else",
    "unwrap",
    "unwrap_or",
    "unwrap_or_default",
    "unwrap_or_else",
    "with_context",
];

const DESERIALIZERS: &[&str] = &["from_reader", "from_slice", "from_str", "from_value"];

const LET_MESSAGE: &str = "型が明示されていません。`let 名前: 型 = ...` と書いてください。";

const PATTERN_MESSAGE: &str = "型が明示されていません。`parse::<型>()` のように書いてください。";

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let nodes = &file.nodes;
    let mut violations = Vec::new();
    for local in &nodes.let_statements {
        if let Some(init) = &local.init
            && !has_type(&local.pat)
            && has_hidden_type(file, &init.expr, init.diverge.is_some())
        {
            let message = if init.diverge.is_some() {
                PATTERN_MESSAGE
            } else {
                LET_MESSAGE
            };
            violations.push(file.violation_at(local.let_token.span, message));
        }
    }
    let let_values = nodes
        .let_expressions
        .iter()
        .map(|expression| &*expression.expr);
    let matched = nodes.matches.iter().map(|matched| &*matched.expr);
    let values = let_values.chain(matched);
    for value in values {
        if has_hidden_type(file, value, true) {
            violations.push(file.violation_at(value.span(), PATTERN_MESSAGE));
        }
    }
    violations
}

fn has_type(pattern: &Pat) -> bool {
    let is_typed = |typed: &PatType| !matches!(*typed.ty, Type::Infer(_));
    matches!(pattern, Pat::Struct(_)) || matches!(pattern, Pat::Type(typed) if is_typed(typed))
}

fn has_hidden_type(file: &ParsedFile<'_>, value: &Expr, may_use_turbofish: bool) -> bool {
    let mut value = value;
    let mut may_use_turbofish = may_use_turbofish;
    loop {
        if let Expr::Try(inner) = value {
            value = &inner.expr;
        } else if let Expr::Await(inner) = value {
            value = &inner.base;
        } else if let Expr::Paren(inner) = value {
            value = &inner.expr;
        } else if let Expr::MethodCall(call) = value {
            if GENERIC_RESULTS.iter().any(|name| call.method == name) {
                let is_standard = call.args.is_empty() || call.method == "partition";
                let has_type = may_use_turbofish && call.turbofish.is_some();
                return is_standard && !has_type;
            }
            if !TYPE_PRESERVING.iter().any(|name| call.method == name) {
                return false;
            }
            may_use_turbofish |= call.args.iter().any(|arg| matches!(arg, Expr::Closure(_)));
            value = &call.receiver;
        } else if let Expr::Call(call) = value {
            return is_default(&call.func) || is_deserializer(file, &call.func, may_use_turbofish);
        } else {
            return false;
        }
    }
}

fn is_deserializer(file: &ParsedFile<'_>, function: &Expr, may_use_turbofish: bool) -> bool {
    let Expr::Path(function) = function else {
        return false;
    };
    let path = RustPath::new(&function.path);
    let [modules @ .., name] = path.names() else {
        return false;
    };
    let is_type = |name: &String| {
        name.contains(|letter: char| letter.is_ascii_uppercase())
            || types::PRIMITIVES.contains(&name.as_str())
    };
    let is_method = function.qself.is_some() || modules.is_empty() || modules.iter().any(is_type);
    let last = function.path.segments.last();
    let has_type = may_use_turbofish && last.is_some_and(|last| !last.arguments.is_empty());
    let is_generic = !is_method && !is_in_this_crate(file, &path);
    DESERIALIZERS.contains(&name.as_str()) && is_generic && !has_type
}

fn is_in_this_crate(file: &ParsedFile<'_>, path: &RustPath) -> bool {
    let imports = file.nodes.imports().into_iter();
    let own_imports = imports.filter(|import| import.path.is_in_this_crate());
    let mut own_names = own_imports.filter_map(|import| import.name);
    let mut modules = file.nodes.modules.iter();
    path.is_in_this_crate()
        || own_names.any(|name| name == path.root())
        || modules.any(|module| module.ident == path.root())
}

fn is_default(function: &Expr) -> bool {
    tokens::compact_text(function) == "Default::default"
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn the_result_of_a_generic_call_has_a_type() {
        let code = r"
            fn f() -> Option<()> {
                let a = text.parse().ok()?;
                let b: u8 = text.parse().ok()?;
                let c = items.iter().collect::<Vec<u8>>();
                let d = text.parse::<u8>().map_err(|error| wrap(error))?;
                let Ok(e) = text.parse::<u8>() else { return None };
                let Ok(g) = text.parse() else { return None };
                let h = items.iter().map(double);
                let i = Default::default();
                let j = parser.parse(text);
                let k = load().await?;
                let l = serde_json::from_str(text)?;
                let m = (Port::from_str(text)?, u8::from_str(text)?);
                let m = u8::from_str(text)?;
                if let Ok(n) = text.parse() {}
                match text.parse::<u8>() { _ => {} }
                let o = items.len();
                let p = serde_json::from_str::<Config>(text)?;
                let Ok(q) = serde_json::from_str::<Config>(text) else { return None };
            }
        ";
        assert_eq!(
            sample_report::lines(code, "untyped-let"),
            [2, 4, 7, 9, 12, 15, 18]
        );
    }

    #[test]
    fn a_placeholder_is_not_a_type() {
        let code = r"
            fn f() {
                let a: _ = text.parse()?;
                let b: Vec<_> = items.iter().collect();
            }
        ";
        assert_eq!(sample_report::lines(code, "untyped-let"), [2]);
    }

    #[test]
    fn a_partition_has_a_type_too() {
        let code = r"
            fn f() {
                let (a, b) = items.iter().partition(|item| item.is_new());
                let (a, b): (Vec<u8>, Vec<u8>) = items.iter().partition(|item| item.is_new());
                let c = text.parse().inspect_err(|error| log(error))?;
            }
        ";
        assert_eq!(sample_report::lines(code, "untyped-let"), [2, 4]);
    }

    #[test]
    fn functions_of_this_crate_return_a_known_type() {
        let code = r"
            use crate::config;
            mod settings;
            fn f() {
                let a = config::from_str(text)?;
                let b = settings::from_str(text)?;
                let c = super::from_str(text)?;
                let d = toml::from_str(text)?;
            }
        ";
        assert_eq!(sample_report::lines(code, "untyped-let"), [7]);
    }

    #[test]
    fn the_message_names_a_way_that_fits_the_pattern() {
        let messages = |code: &str| sample_report::messages(code, "untyped-let");
        let variable = messages("fn f() { let a = text.parse()?; }");
        assert!(variable[0].contains("`let 名前: 型 = ...`"), "{variable:?}");
        for code in [
            "fn f() { let Ok(a) = text.parse() else { return }; }",
            "fn f() { if let Ok(a) = text.parse() {} }",
        ] {
            let pattern = messages(code);
            assert!(pattern[0].contains("`parse::<型>()`"), "{pattern:?}");
        }
    }
}
