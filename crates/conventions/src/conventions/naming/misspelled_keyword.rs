use crate::syntax::ParsedFile;
use crate::violation::Violation;

const MISSPELLED: &[(&str, &str)] = &[
    ("konst", "const"),
    ("krate", "crate"),
    ("strukt", "struct"),
    ("typ", "type"),
];

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for ident in file.declared_non_type_names() {
        for (misspelled, word) in MISSPELLED {
            if ident == misspelled {
                let message = format!(
                    "`{misspelled}` は予約語を崩した綴りです。`{word}_` に変更してください。"
                );
                violations.push(file.violation_at(ident.span(), &message));
            }
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn only_whole_names_are_checked() {
        let code = r"
            fn krate(typ: u8) {}
            fn krate_name(type_: u8, r#enum: u8) {}
            use syn as krate;
            fn f<const typ: u8>() {}
        ";
        assert_eq!(
            sample_report::lines(code, "misspelled-keyword"),
            [1, 1, 3, 4]
        );
    }
}
