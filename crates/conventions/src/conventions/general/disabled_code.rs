use crate::syntax::{ParsedFile, cfg};
use crate::violation::Violation;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for condition in cfg::find_conditions(file.tokens.clone()) {
        if condition.is_never_true() {
            let message = "この条件が真になることはありません。コードを削除してください。";
            violations.push(file.violation_at(condition.span, message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn a_condition_can_be_true() {
        let code = r"
            #[cfg(any())]
            fn a() {}
            #[cfg(false)]
            fn b() {}
            #[cfg_attr(false, derive(Debug))]
            struct S;
            #[cfg(any(unix, windows))]
            fn c() { if cfg!(any()) {} }
        ";
        assert_eq!(sample_report::lines(code, "disabled-code"), [1, 3, 5, 8]);
    }
}
