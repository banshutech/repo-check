use proc_macro2::{Delimiter, Span, TokenStream, TokenTree};
use repository::LineNumber;
use std::ops::RangeInclusive;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{
    ExprConst, ImplItemConst, ImplItemFn, ItemConst, ItemFn, ItemMacro, ItemStatic, TraitItemConst,
    Variant,
};

#[derive(Default)]
pub struct ConstLines {
    ranges: Vec<RangeInclusive<LineNumber>>,
}

impl ConstLines {
    pub fn of(text: &str) -> Self {
        let mut lines = Self::default();
        if let Ok(file) = syn::parse_file(text) {
            lines.visit_file(&file);
        }
        lines
    }

    pub fn contains(&self, line: LineNumber) -> bool {
        self.ranges.iter().any(|range| range.contains(&line))
    }

    fn add(&mut self, span: Span) {
        self.add_lines(span, span);
    }

    fn add_lines(&mut self, first: Span, last: Span) {
        let first = LineNumber::new(first.start().line);
        let last = LineNumber::new(last.end().line);
        self.ranges.push(first..=last);
    }

    fn add_macro(&mut self, body: TokenStream) {
        let tokens: Vec<TokenTree> = body.into_iter().collect();
        for (index, token) in tokens.iter().enumerate() {
            if let TokenTree::Group(group) = token {
                self.add_macro(group.stream());
            }
            if matches!(token, TokenTree::Ident(name) if name == "const")
                && let Some(end) = tokens[index..].iter().find(|token| ends_item(token))
            {
                self.add_lines(token.span(), end.span());
            }
        }
    }
}

fn ends_item(token: &TokenTree) -> bool {
    match token {
        TokenTree::Group(group) => group.delimiter() == Delimiter::Brace,
        TokenTree::Punct(punct) => punct.as_char() == ';',
        TokenTree::Ident(_) | TokenTree::Literal(_) => false,
    }
}

impl<'ast> Visit<'ast> for ConstLines {
    fn visit_expr_const(&mut self, block: &'ast ExprConst) {
        self.add(block.span());
    }

    fn visit_impl_item_const(&mut self, item: &'ast ImplItemConst) {
        self.add(item.span());
    }

    fn visit_impl_item_fn(&mut self, function: &'ast ImplItemFn) {
        if function.sig.constness.is_some() {
            self.add(function.block.span());
        }
        visit::visit_impl_item_fn(self, function);
    }

    fn visit_item_const(&mut self, item: &'ast ItemConst) {
        self.add(item.span());
    }

    fn visit_item_fn(&mut self, function: &'ast ItemFn) {
        if function.sig.constness.is_some() {
            self.add(function.block.span());
        }
        visit::visit_item_fn(self, function);
    }

    fn visit_item_macro(&mut self, item: &'ast ItemMacro) {
        self.add_macro(item.mac.tokens.clone());
    }

    fn visit_item_static(&mut self, item: &'ast ItemStatic) {
        self.add(item.span());
    }

    fn visit_trait_item_const(&mut self, item: &'ast TraitItemConst) {
        self.add(item.span());
    }

    fn visit_variant(&mut self, variant: &'ast Variant) {
        if let Some((_, value)) = &variant.discriminant {
            self.add(value.span());
        }
        visit::visit_variant(self, variant);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_that_must_be_const_is_known() {
        let text = r"const A: u8 = 1;
fn f() { let x = 1; }
impl S {
    const fn g() {
        1
    }
}
enum E { X = A as isize }
fn h(x: u64) -> [u8; 4] { [x as u8; 4] }
fn i() -> usize { const { A as usize } }
macro_rules! m {
    () => {
        const B: [u8; 2] = [
            A as u8,
        ];
    };
}
";
        let lines = ConstLines::of(text);
        let found: Vec<usize> = (1..=17)
            .filter(|line| lines.contains(LineNumber::new(*line)))
            .collect();
        assert_eq!(found, [1, 4, 5, 6, 8, 10, 13, 14, 15]);
    }
}
