use crate::syntax::{ParsedFile, attributes, rust_path, tokens};
use crate::violation::Violation;
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use repository::LineNumber;
use std::ops::Range;
use syn::spanned::Spanned;
use syn::{Expr, Meta};

const MESSAGE: &str = "コメントは禁止です。削除してください。";

const NOTE: &str = "// SAFETY:";

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut comments = Comments {
        file,
        text: file.text_without_shebang(),
        clap_types: clap_types(file),
        extern_blocks: extern_blocks(file),
        token_end: 0,
        violations: Vec::new(),
    };
    comments.visit(comments.text.parse().unwrap_or_default());
    comments.check_before(comments.text.len(), &[]);
    comments.violations.extend(check_doc_attributes(file));
    comments.violations
}

struct Comments<'file> {
    file: &'file ParsedFile<'file>,
    text: &'file str,
    clap_types: Vec<Range<usize>>,
    extern_blocks: Vec<Range<usize>>,
    token_end: usize,
    violations: Vec<Violation>,
}

impl Comments<'_> {
    fn visit(&mut self, tokens: TokenStream) {
        let tokens: Vec<TokenTree> = tokens.into_iter().collect();
        for (index, token) in tokens.iter().enumerate() {
            let range = token.span().byte_range();
            if is_comment(self.text.get(range.start..).unwrap_or_default()) {
                continue;
            }
            self.check_before(range.start, &tokens[index..]);
            if let TokenTree::Group(group) = token {
                self.token_end = group.span_open().byte_range().end;
                self.visit(group.stream());
                self.check_before(group.span_close().byte_range().start, &[]);
            }
            self.token_end = range.end;
        }
    }

    fn check_before(&mut self, token_start: usize, next: &[TokenTree]) {
        let gap = self.text.get(self.token_end..token_start);
        let gap = gap.unwrap_or_default().trim_end();
        let comment = gap.trim_start_matches(|character| character != '/');
        if comment.is_empty() {
            return;
        }
        let start = self.token_end + gap.len() - comment.len();
        let is_in = |ranges: &[Range<usize>]| ranges.iter().any(|range| range.contains(&start));
        let is_clap_help = is_in(&self.clap_types) && is_documentation(comment);
        if !is_clap_help && !is_safety(comment, next, is_in(&self.extern_blocks)) {
            let line = LineNumber::at_offset(self.text, start);
            self.violations
                .push(self.file.violation_on_line(line, MESSAGE));
        }
    }
}

fn is_comment(text: &str) -> bool {
    text.starts_with("//") || text.starts_with("/*")
}

fn is_documentation(comment: &str) -> bool {
    let mut lines = comment.lines().map(str::trim);
    lines.all(|line| line.is_empty() || is_doc_line(line))
}

fn is_doc_line(line: &str) -> bool {
    line.starts_with("///") && !line.starts_with("////")
}

fn is_safety(comment: &str, next: &[TokenTree], is_in_extern_block: bool) -> bool {
    let end = next.iter().position(ends_statement);
    let statement = &next[..end.map_or(next.len(), |end| end + 1)];
    if comment.starts_with("/// # Safety") {
        let is_safe =
            tokens::count_ident(&statement.iter().cloned().collect::<TokenStream>(), "safe") > 0;
        let is_unsafe =
            is_in_extern_block || statement.iter().any(|token| is_word(token, "unsafe"));
        return is_documentation(comment) && is_unsafe && !is_safe;
    }
    let is_note_line =
        |line: &str| line.starts_with("//") && !line.starts_with("//!") && !is_doc_line(line);
    let mut lines = comment.lines().map(str::trim);
    let is_note = lines.all(|line| line.is_empty() || is_note_line(line));
    comment.starts_with(NOTE) && is_note && statement.iter().any(contains_unsafe)
}

fn is_word(token: &TokenTree, word: &str) -> bool {
    matches!(token, TokenTree::Ident(name) if name == word)
}

fn ends_statement(token: &TokenTree) -> bool {
    match token {
        TokenTree::Group(group) => group.delimiter() == Delimiter::Brace,
        TokenTree::Punct(_) | TokenTree::Ident(_) | TokenTree::Literal(_) => {
            tokens::is_punct(token, ';')
        }
    }
}

fn contains_unsafe(token: &TokenTree) -> bool {
    match token {
        TokenTree::Ident(_) => is_word(token, "unsafe"),
        TokenTree::Group(group) => {
            let mut inside = group.stream().into_iter();
            group.delimiter() != Delimiter::Brace && inside.any(|token| contains_unsafe(&token))
        }
        TokenTree::Punct(_) | TokenTree::Literal(_) => false,
    }
}

fn check_doc_attributes(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for attribute in file.expanded_attributes {
        if let Meta::NameValue(meta) = &attribute.meta
            && rust_path::path_is(&meta.path, "doc")
            && !tokens::is_doc_comment(attribute.span)
            && !includes_file(&meta.value)
        {
            violations.push(file.violation_at(attribute.span, MESSAGE));
        }
    }
    violations
}

fn includes_file(value: &Expr) -> bool {
    matches!(value, Expr::Macro(call) if rust_path::path_is(&call.mac.path, "include_str"))
}

fn extern_blocks(file: &ParsedFile<'_>) -> Vec<Range<usize>> {
    let blocks = file.nodes.extern_blocks.iter();
    blocks.map(|block| block.span().byte_range()).collect()
}

fn clap_types(file: &ParsedFile<'_>) -> Vec<Range<usize>> {
    let clap_derives = ["Parser", "Args", "Subcommand", "ValueEnum"];
    let definitions = file.nodes.type_definitions().into_iter();
    let read_by_clap = definitions
        .filter(|definition| attributes::derives_any(definition.attributes, &clap_derives));
    read_by_clap
        .map(|definition| definition.item.span().byte_range())
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn reports_every_kind_of_comment() {
        let code = r##"
            //! module
            // line
            /// item
            fn a() {
                let x = 1; // trailing
                /* block */
                f(x, /* inline */ 2);
            }
            /** block doc */
            #[doc = "written out"]
            #[cfg_attr(x, doc = "hidden")]
            fn b() {}
            macro_rules! m {
                () => {
                    // in a macro
                };
            }
            // last
        "##;
        assert_eq!(
            sample_report::lines(code, "comment"),
            [1, 5, 7, 9, 10, 11, 15, 18]
        );
    }

    #[test]
    fn text_that_looks_like_a_comment_is_not_one() {
        let code = r##"
            #[doc(hidden)]
            pub const URL: &str = "https://example.com // x";
            const RAW: &str = r#"/* x */"#;
            const HALF: i32 = 4 / 2;
        "##;
        assert_eq!(sample_report::lines(code, "comment"), [0; 0]);
        let script = "#!/usr/bin/env -S a//b\nfn main() {}\n// x\n";
        assert_eq!(sample_report::lines(script, "comment"), [3]);
        assert_eq!(
            sample_report::lines("\u{feff}fn é() {}\n// x\n", "comment"),
            [2]
        );
        assert_eq!(
            sample_report::lines("// x\r\nfn a() {}\r\n// y\r\n", "comment"),
            [1, 3]
        );
    }

    #[test]
    fn unsafe_code_may_say_why_it_is_safe() {
        let code = r#"
            /// # Safety
            ///
            /// `x` must be valid.
            pub unsafe fn read(x: *const u8) -> u8 {
                // SAFETY: the caller promises
                //
                // that `x` is valid.
                unsafe { *x }
            }
            // SAFETY: `S` has no fields.
            unsafe impl Send for S {}
            fn f() {
                // SAFETY: no pointer here.
                let y = 1;
                // note
                // SAFETY: valid.
                unsafe { g() };
                // SAFETY: nothing follows.
            }
            /// # Safety
            fn safe() { unsafe { g() } }
            /// Reads.
            ///
            /// # Safety
            unsafe fn h() {}
            // SAFETY: a note
            /// and a doc comment.
            unsafe fn i() {}
            // SAFETY: a function pointer is not a definition.
            static F: Option<fn(u8)> = Some(unsafe { g() });
            // SAFETY: no other symbol has this name.
            #[unsafe(no_mangle)]
            extern "C" fn start() {}
            unsafe extern "C" {
                // SAFETY: it has no conditions.
                safe fn stop();
                // SAFETY: nothing changes it.
                safe static LIMIT: u8;
            }
        "#;
        assert_eq!(
            sample_report::lines(code, "comment"),
            [13, 15, 18, 20, 22, 26, 35, 37]
        );
    }

    #[test]
    fn a_note_belongs_to_unsafe_code_right_after_it() {
        let code = r"
            fn f() {
                // SAFETY: the loop is long.
                for item in items { g(item); unsafe { h(item) } }
                // SAFETY: the closure is long.
                items.for_each(|item| { unsafe { h(item) } });
                // SAFETY: valid.
                let x = Some(unsafe { h(1) });
            }
        ";
        assert_eq!(sample_report::lines(code, "comment"), [2, 4]);
    }

    #[test]
    fn functions_in_extern_blocks_are_unsafe_unless_they_say_safe() {
        let code = r#"
            unsafe extern "C" {
                /// # Safety
                ///
                /// `x` must be valid.
                fn read(x: *const u8);
                /// # Safety
                safe fn stop();
            }
        "#;
        assert_eq!(sample_report::lines(code, "comment"), [6]);
    }

    #[test]
    fn four_slashes_are_not_documentation() {
        let code = r"
            #[derive(clap::Parser)]
            struct Options {
                //// The port.
                port: u16,
            }
            /// # Safety
            //// None.
            unsafe fn f() {}
        ";
        assert_eq!(sample_report::lines(code, "comment"), [3, 6]);
    }

    #[test]
    fn documentation_may_be_included_from_a_file() {
        let code = "#![doc = include_str!(\"../README.md\")]\n#![doc = concat!(\"a\", \"b\")]\n";
        assert_eq!(sample_report::lines(code, "comment"), [2]);
    }

    #[test]
    fn an_invisible_character_is_not_a_comment() {
        assert_eq!(
            sample_report::lines("fn f()\u{200e} {}\n", "comment"),
            [0; 0]
        );
    }

    #[test]
    fn clap_reads_its_help_from_doc_comments() {
        let code = r#"
            /// The help.
            #[derive(Debug, clap::Parser)]
            struct Options {
                /// The port.
                ///
                /// More.
                port: u16,
                // note
                host: String,
            }
            /// A command.
            #[derive(Subcommand)]
            enum Command {
                /// Runs.
                Run,
            }
            /// Not for clap.
            #[derive(Debug)]
            struct Other {
                /// A field.
                x: u8,
            }
        "#;
        assert_eq!(sample_report::lines(code, "comment"), [8, 17, 20]);
    }
}
