use crate::syntax::ParsedFile;
use crate::violation::Violation;
use syn::Expr;
use syn::spanned::Spanned;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for range in &file.nodes.ranges {
        for bound in [&range.start, &range.end].into_iter().flatten() {
            if matches!(&**bound, Expr::Binary(_) | Expr::Cast(_)) {
                let message =
                    "範囲の端の式に括弧がありません。`0..(n - 1)` のように囲んでください。";
                violations.push(file.violation_at(bound.span(), message));
            }
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn calculated_bounds_have_parentheses() {
        let code = r"
            fn f() {
                a[0..n - 1];
                a[n + 1..];
                a[0..(n - 1)];
                a[..b.len()];
                a[0..n as usize];
            }
        ";
        assert_eq!(
            sample_report::lines(code, "unparenthesized-range"),
            [2, 3, 6]
        );
    }
}
