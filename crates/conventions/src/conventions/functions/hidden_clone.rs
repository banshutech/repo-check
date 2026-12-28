use crate::syntax::{Function, ParsedFile, clone_methods, setters, tokens, types};
use crate::violation::Violation;
use proc_macro2::Span;
use quote::ToTokens;
use syn::{Pat, Stmt, Type};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for function in file.nodes.functions_outside_trait_impls() {
        let clone = find_clone_at_start(&function);
        if let Some(span) = clone.or_else(|| find_cloning_setter(&function)) {
            let message = "参照を受け取って複製しています。値で受け取ってください。";
            violations.push(file.violation_at(span, message));
        }
    }
    violations
}

fn find_clone_at_start(function: &Function<'_>) -> Option<Span> {
    let (first, rest) = function.body?.stmts.split_first()?;
    let Stmt::Local(first) = first else {
        return None;
    };
    let value = tokens::compact_text(&*first.init.as_ref()?.expr);
    let source = cloned_parameter(function, &value)?;
    let pattern = if let Pat::Type(typed) = &first.pat {
        &typed.pat
    } else {
        &first.pat
    };
    let is_replaced = matches!(pattern, Pat::Ident(name) if name.ident == source);
    let is_needed_twice = !is_replaced && rest.iter().any(|statement| uses(statement, source));
    (!is_needed_twice).then_some(first.let_token.span)
}

fn uses(statement: &Stmt, name: &str) -> bool {
    let is_in_text = |text: &str| {
        [format!("{{{name}}}"), format!("{{{name}:")]
            .iter()
            .any(|place| text.contains(place))
    };
    let mut literals = tokens::literals(statement.to_token_stream()).into_iter();
    tokens::count_ident(statement, name) > 0
        || literals.any(|literal| is_in_text(&literal.to_string()))
}

fn find_cloning_setter(function: &Function<'_>) -> Option<Span> {
    let body = tokens::compact_text(function.only_expression()?);
    let (_, value) = setters::field_and_value(&body)?;
    cloned_parameter(function, value)?;
    let is_setter = function.name().starts_with("set_");
    is_setter.then(|| function.signature.ident.span())
}

fn cloned_parameter<'text>(function: &Function<'_>, expression: &'text str) -> Option<&'text str> {
    let parameters = function.named_parameters();
    let borrowed = |name: &str| {
        let parameter = parameters.iter().find(|parameter| parameter.name == name)?;
        if let Type::Reference(ty) = parameter.ty
            && ty.mutability.is_none()
        {
            return Some(&*ty.elem);
        }
        None
    };
    let source = clone_methods::cloned_source(expression);
    let text = expression.strip_suffix(".to_string()");
    let text = text.filter(|name| borrowed(name).is_some_and(|ty| types::is(ty, "str")));
    source.filter(|name| borrowed(name).is_some()).or(text)
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn a_function_that_needs_ownership_takes_the_value() {
        let code = r#"
            fn a(list: &List) { let mut own = list.clone(); own.sort(); }
            fn b(list: &List) { let list = list.clone(); send(list); }
            fn c(list: &List) { let own = list.clone(); send(own, list); }
            fn d(list: List) { let own = list.clone(); send(own, 1); }
            fn f(list: &List) { let own = list.clone(); println!("{list} {own}"); }
            impl S { fn set_name(&mut self, name: &str) { self.name = name.to_owned(); } }
            impl S { fn set_dir(&mut self, dir: &Path) { self.dir = dir.to_path_buf(); } }
            fn e(list: &List) { check(); let own = list.clone(); }
            fn g(names: &[String]) { let mut own = names.to_vec(); own.sort(); }
            fn h(list: &List) { let list: List = list.clone(); send(list); }
            fn i(list: &List) { let own = list.clone(); if x { listing.go(own) } }
            fn j(name: &str) { let own = name.to_string(); send(own); }
            fn k(id: &Id) { let text = id.to_string(); send(text); }
            impl S { fn set_nick(&mut self, name: &str) { self.nick = Some(name.to_owned()); } }
        "#;
        assert_eq!(
            sample_report::lines(code, "hidden-clone"),
            [1, 2, 6, 7, 9, 10, 11, 12, 14]
        );
    }
}
