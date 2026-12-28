use crate::syntax::ParsedFile;
use crate::violation::Violation;
use syn::punctuated::Punctuated;
use syn::{GenericParam, Generics, Lifetime, Token};

const MESSAGE: &str = "ライフタイムの名前が1文字です。意味のわかる名前に変更してください。";

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let nodes = &file.nodes;
    let mut found = Vec::new();
    for generics in type_generics(file) {
        found.extend(find_one_letter(&generics.params));
    }
    for function in nodes.functions() {
        found.extend(find_one_letter_if_many(&function.signature.generics.params));
    }
    for binder in &nodes.lifetime_binders {
        found.extend(find_one_letter_if_many(&binder.lifetimes));
    }
    let violations = found.into_iter();
    violations
        .map(|lifetime| file.violation_at(lifetime.apostrophe, MESSAGE))
        .collect()
}

fn type_generics<'ast>(file: &ParsedFile<'ast>) -> Vec<&'ast Generics> {
    let definitions = file.nodes.type_definitions().into_iter();
    let mut found: Vec<&Generics> = definitions.map(|definition| definition.generics).collect();
    found.extend(file.nodes.aliases.iter().map(|item| &item.generics));
    found.extend(file.nodes.traits.iter().map(|item| &item.generics));
    found
}

fn find_one_letter(parameters: &Punctuated<GenericParam, Token![,]>) -> Vec<&Lifetime> {
    let lifetimes = parameters.iter().filter_map(|parameter| match parameter {
        GenericParam::Lifetime(parameter) => Some(&parameter.lifetime),
        GenericParam::Type(_) | GenericParam::Const(_) => None,
    });
    lifetimes
        .filter(|lifetime| lifetime.ident.to_string().chars().count() == 1)
        .collect()
}

fn find_one_letter_if_many(parameters: &Punctuated<GenericParam, Token![,]>) -> Vec<&Lifetime> {
    let mut short = find_one_letter(parameters);
    if short.len() <= 2 {
        short.clear();
    }
    short
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn definitions_need_real_names_and_functions_may_use_two_letters() {
        let code = r"
            struct A<'a>(&'a str);
            struct B<'text>(&'text str);
            impl<'a> A<'a> {}
            trait T<'字> {}
            type C<'a> = &'a str;
            fn f<'a, 'b>(x: &'a str, y: &'b str) -> &'a str { x }
            fn g<'a, 'b, 'c>(x: &'a str, y: &'b str, z: &'c str) {}
            fn h(x: impl for<'a> Fn(&'a str) -> &'a str) {}
        ";
        assert_eq!(
            sample_report::lines(code, "one-letter-lifetime"),
            [1, 4, 5, 7, 7, 7]
        );
    }
}
