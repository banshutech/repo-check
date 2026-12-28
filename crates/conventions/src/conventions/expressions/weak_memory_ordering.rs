use crate::syntax::{ParsedFile, tokens};
use crate::violation::Violation;
use proc_macro2::{TokenStream, TokenTree};

const WEAK: &[&str] = &["Relaxed", "Acquire", "Release", "AcqRel"];

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let names = names_of_ordering(file);
    let mut violations = Vec::new();
    for window in tokens::flatten(file.tokens.clone()).windows(4) {
        let [TokenTree::Ident(name), first, second, variants] = window else {
            continue;
        };
        if !names.contains(&name.to_string())
            || !tokens::is_punct(first, ':')
            || !tokens::is_punct(second, ':')
        {
            continue;
        }
        for variant in tokens::idents(TokenStream::from(variants.clone())) {
            if WEAK.iter().any(|weak| variant == weak) {
                let message = format!("`{variant}` は禁止です。`SeqCst` を使用してください。");
                violations.push(file.violation_at(variant.span(), &message));
            }
        }
    }
    violations
}

fn names_of_ordering(file: &ParsedFile<'_>) -> Vec<String> {
    let mut names = vec!["Ordering".to_owned()];
    for import in file.nodes.imports() {
        if import.path.ends_with("atomic::Ordering") {
            names.extend(import.name);
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn finds_weak_orderings_in_paths_imports_and_macros() {
        let code = r"
            use core::sync::atomic::Ordering::Relaxed;
            use core::sync::atomic::Ordering::{AcqRel, SeqCst};
            fn f(ready: &AtomicBool) {
                ready.store(true, Ordering::Release);
                assert!(ready.load(atomic::Ordering::Acquire));
                ready.store(true, Ordering::SeqCst);
                ready.store(true, AtomicOrdering::Relaxed);
            }
            use std::sync::atomic::Ordering as AtomicOrdering;
        ";
        assert_eq!(
            sample_report::lines(code, "weak-memory-ordering"),
            [1, 2, 4, 5, 7]
        );
    }

    #[test]
    fn other_types_with_the_same_variant_names_are_fine() {
        let code = r"
            fn f(a: u8, b: u8) -> bool {
                a.cmp(&b) == Ordering::Less || kind() == MessageType::Release
            }
        ";
        assert!(sample_report::lines(code, "weak-memory-ordering").is_empty());
    }
}
