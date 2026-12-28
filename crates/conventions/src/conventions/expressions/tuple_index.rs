use crate::syntax::ParsedFile;
use crate::violation::Violation;
use syn::Member;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for access in &file.nodes.field_accesses {
        if let Member::Unnamed(index) = &access.member
            && index.index > 0
        {
            let message =
                "タプルの要素を番号で参照しています。`let (a, b) = ...` で名前を付けてください。";
            violations.push(file.violation_at(index.span, message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn the_only_field_of_a_newtype_may_be_read_by_number() {
        let code = r"
            fn f(pair: (u8, u8), meters: Meters) {
                assert_eq!(pair.1, 2);
                g(meters.0);
                list.sort_by_key(|entry| entry.2);
            }
        ";
        assert_eq!(sample_report::lines(code, "tuple-index"), [2, 4]);
    }
}
