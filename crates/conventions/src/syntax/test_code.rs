use super::{cfg, rust_path};
use proc_macro2::{LineColumn, Span};
use std::ops::Range;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{
    Attribute, File, ImplItemConst, ImplItemFn, ItemConst, ItemEnum, ItemFn, ItemImpl, ItemMacro,
    ItemMod, ItemStatic, ItemStruct, ItemTrait, ItemType, ItemUnion, ItemUse, Meta, TraitItemConst,
    TraitItemFn,
};

const TEST_ATTRIBUTES: &[&str] = &["rstest", "test", "test_case", "wasm_bindgen_test"];

pub fn is_test_attribute(meta: &Meta) -> bool {
    let last = meta.path().segments.last();
    last.is_some_and(|last| TEST_ATTRIBUTES.iter().any(|name| last.ident == name))
}

pub fn marks_test_code(attribute: &Attribute) -> bool {
    if is_test_attribute(&attribute.meta) {
        return true;
    }
    let Meta::List(list) = &attribute.meta else {
        return false;
    };
    let conditions = cfg::parse_conditions(list.tokens.clone());
    let mut conditions = conditions.iter();
    rust_path::path_is(&list.path, "cfg")
        && conditions.any(|condition| condition.holds_only_in_tests())
}

pub struct TestCode {
    whole_file: bool,
    ranges: Vec<Range<LineColumn>>,
}

impl TestCode {
    pub fn find(ast: &File, is_test_file: bool) -> Self {
        let whole_file = is_test_file || ast.attrs.iter().any(marks_test_code);
        let mut finder = TestRanges::default();
        if !whole_file {
            finder.visit_file(ast);
        }
        Self {
            whole_file,
            ranges: finder.ranges,
        }
    }

    pub fn contains(&self, span: Span) -> bool {
        let start = span.start();
        self.whole_file || self.ranges.iter().any(|range| range.contains(&start))
    }
}

#[derive(Default)]
struct TestRanges {
    ranges: Vec<Range<LineColumn>>,
}

macro_rules! find_marked {
    ($($visit:ident($item:ty);)*) => {
        $(fn $visit(&mut self, item: &'ast $item) {
            if item.attrs.iter().any(marks_test_code) {
                let span = item.span();
                self.ranges.push(span.start()..span.end());
            } else {
                visit::$visit(self, item);
            }
        })*
    };
}

impl<'ast> Visit<'ast> for TestRanges {
    find_marked! {
        visit_impl_item_const(ImplItemConst);
        visit_impl_item_fn(ImplItemFn);
        visit_item_const(ItemConst);
        visit_item_enum(ItemEnum);
        visit_item_fn(ItemFn);
        visit_item_impl(ItemImpl);
        visit_item_macro(ItemMacro);
        visit_item_mod(ItemMod);
        visit_item_static(ItemStatic);
        visit_item_struct(ItemStruct);
        visit_item_trait(ItemTrait);
        visit_item_type(ItemType);
        visit_item_union(ItemUnion);
        visit_item_use(ItemUse);
        visit_trait_item_const(TraitItemConst);
        visit_trait_item_fn(TraitItemFn);
    }
}

#[cfg(test)]
mod tests {
    use crate::sources::SourceIndex;
    use crate::syntax::{ParsedFile, SyntaxTree};
    use proc_macro2::{TokenStream, TokenTree};
    use repository::{Repository, TextFile};
    use std::collections::BTreeMap;
    use std::path::Path;

    fn marked(text: &str, path: &str) -> Vec<usize> {
        fn collect(tokens: TokenStream, file: &ParsedFile<'_>, lines: &mut Vec<usize>) {
            for token in tokens {
                match token {
                    TokenTree::Ident(name) if name == "mark" && file.is_test_code(name.span()) => {
                        lines.push(name.span().start().line);
                    }
                    TokenTree::Group(group) => collect(group.stream(), file, lines),
                    TokenTree::Ident(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => {}
                }
            }
        }
        let input = TextFile::new(path, &testing::unindent(text));
        let repository = Repository::from_files(vec![input.clone()]);
        let tree = SyntaxTree::parse(&input.text).expect("the code is Rust");
        let trees = BTreeMap::from([(Path::new(path), tree)]);
        let index = SourceIndex::new(&repository, &trees);
        let file = ParsedFile::new(&input, &trees[Path::new(path)], &index);
        let mut lines = Vec::new();
        collect(file.tokens.clone(), &file, &mut lines);
        lines
    }

    #[test]
    fn finds_test_code_inside_other_code() {
        let text = r#"
            impl S {
                #[cfg(test)]
                fn mark() {}
                fn f() { mark }
            }
            trait T {
                #[cfg(test)]
                fn mark();
            }
            fn g() {
                #[cfg(test)]
                use mark::a;
                mark;
            }
        "#;
        assert_eq!(marked(text, "src/lib.rs"), [3, 8, 12]);
        assert_eq!(marked("fn mark() {}\n", "tests/a.rs"), [1]);
        assert_eq!(marked("fn mark() {}\n", "examples/a.rs"), [0; 0]);
        assert_eq!(
            marked(
                r#"
            #![cfg(test)]
            fn mark() {}
        "#,
                "src/lib.rs"
            ),
            [2]
        );
        assert_eq!(
            marked("#[cfg(test)] fn a() {} fn mark() {}\n", "src/lib.rs"),
            [0; 0]
        );
    }

    #[test]
    fn functions_with_a_test_attribute_are_test_code() {
        let text = r#"
            #[test]
            fn mark() {}
            #[tokio::test]
            async fn mark() {}
            fn mark() {}
        "#;
        assert_eq!(marked(text, "src/lib.rs"), [2, 4]);
    }
}
