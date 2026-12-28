use crate::conventions;
use crate::report_entry::ReportEntry;
use crate::sources::SourceIndex;
use crate::syntax::{ParsedFile, SyntaxTree};
use crate::violation::Violation;
use proc_macro2::Span;
use repository::{LineNumber, Repository, TextFile};
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct Report {
    pub entries: Vec<ReportEntry>,
}

impl Report {
    #[must_use]
    pub fn new(repository: &Repository) -> Self {
        let mut syntax_errors = toml_and_encoding_errors(repository);
        let mut trees = BTreeMap::new();
        for (path, file) in &repository.rust_files {
            match SyntaxTree::parse(&file.text) {
                Ok(tree) => {
                    trees.insert(path.as_path(), tree);
                }
                Err(error) => syntax_errors.push(syntax_error(file, &error)),
            }
        }
        let index = SourceIndex::new(repository, &trees);
        let mut entries = label(syntax_errors, conventions::SYNTAX_ERROR);
        for (path, tree) in &trees {
            let file = &repository.rust_files[*path];
            entries.extend(check_file(&ParsedFile::new(file, tree, &index)));
        }
        entries.extend(check_repository(repository, &index));
        entries.sort();
        entries.dedup();
        Self { entries }
    }
}

fn toml_and_encoding_errors(repository: &Repository) -> Vec<Violation> {
    let mut violations = Vec::new();
    for error in &repository.toml_syntax_errors {
        let message = syntax_error_message(&error.message);
        violations.push(Violation::on_line(&error.path, error.line, &message));
    }
    for path in &repository.non_utf8_files {
        let message = "UTF-8 ではないファイルです。UTF-8 で保存してください。";
        violations.push(Violation::on_line(path, LineNumber::FIRST, message));
    }
    violations
}

fn syntax_error(file: &TextFile, error: &syn::Error) -> Violation {
    let message = syntax_error_message(&error.to_string());
    let span: Span = error.span();
    let is_at_the_end = span.byte_range() == (0..0);
    if is_at_the_end {
        let last_line = LineNumber::new(file.text.lines().count());
        return Violation::on_line(&file.path, last_line, &message);
    }
    let start = span.start();
    Violation {
        path: file.path.clone(),
        line: LineNumber::new(start.line),
        column: start.column + 1,
        message,
    }
}

fn syntax_error_message(reason: &str) -> String {
    format!("構文エラーがあります（{reason}）。修正してください。")
}

fn check_file(file: &ParsedFile<'_>) -> Vec<ReportEntry> {
    let mut entries = Vec::new();
    for convention in conventions::ALL {
        if let Some(check) = convention.file_check {
            entries.extend(label(check(file), convention.id));
        }
    }
    entries
}

fn check_repository(repository: &Repository, index: &SourceIndex<'_>) -> Vec<ReportEntry> {
    let mut entries = Vec::new();
    for convention in conventions::ALL {
        if let Some(check) = convention.repository_check {
            entries.extend(label(check(repository), convention.id));
        }
        if let Some(check) = convention.target_check {
            entries.extend(label(check(repository, index), convention.id));
        }
    }
    entries
}

fn label(violations: Vec<Violation>, convention_id: &'static str) -> Vec<ReportEntry> {
    let entries = violations.into_iter().map(|violation| ReportEntry {
        violation,
        convention_id,
    });
    entries.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_report;

    fn places_and_conventions(files: &str) -> Vec<String> {
        let entries = sample_report::all_entries(files).into_iter();
        let places = entries.map(|entry| {
            let Violation { line, column, .. } = entry.violation;
            let path = entry.path().display();
            format!("{path}:{line}:{column} {}", entry.convention_id)
        });
        places.collect()
    }

    #[test]
    fn entries_are_sorted_by_their_place() {
        let files = concat!(
            "// file: src/main.rs\n#[ctor::ctor]\nfn a() {} \nfn main() {}\n",
            "// file: a.rs\n#[ctor::ctor]\nfn a() {}\n",
        );
        let expected = [
            "a.rs:1:1 code-before-main",
            "src/main.rs:1:1 code-before-main",
            "src/main.rs:2:1 trailing-space",
        ];
        assert_eq!(places_and_conventions(files), expected);
    }

    #[test]
    fn a_syntax_error_does_not_stop_the_other_checks() {
        let files = r"
            // file: src/a.rs
            fn ()
            // file: src/b.rs
            #[ctor::ctor]
            fn a() {}
            // file: Cargo.toml
            [package]
            name =
        ";
        let expected = [
            "Cargo.toml:2:1 syntax-error",
            "src/a.rs:1:4 syntax-error",
            "src/b.rs:1:1 code-before-main",
        ];
        assert_eq!(places_and_conventions(files), expected);
    }

    #[test]
    fn a_file_that_ends_too_early_is_reported_at_its_end() {
        let files = "// file: src/a.rs\nfn a() {}\n\npub struct S\n";
        assert_eq!(places_and_conventions(files), ["src/a.rs:3:1 syntax-error"]);
        let files = "// file: src/a.rs\nfn (\n";
        assert_eq!(places_and_conventions(files), ["src/a.rs:1:4 syntax-error"]);
    }

    #[test]
    fn a_shebang_is_not_a_syntax_error() {
        let files = "// file: src/main.rs\n#!/usr/bin/env run\n#[ctor::ctor]\nfn main() {}\n";
        assert_eq!(
            places_and_conventions(files),
            ["src/main.rs:2:1 code-before-main"]
        );
    }
}
