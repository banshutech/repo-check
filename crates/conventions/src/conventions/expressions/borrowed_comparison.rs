use crate::syntax::ParsedFile;
use crate::violation::Violation;
use syn::spanned::Spanned;
use syn::{BinOp, Expr};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for comparison in &file.nodes.binaries {
        let is_comparison = matches!(
            comparison.op,
            BinOp::Eq(_) | BinOp::Ne(_) | BinOp::Lt(_) | BinOp::Le(_) | BinOp::Gt(_) | BinOp::Ge(_)
        );
        let (left, right) = (&*comparison.left, &*comparison.right);
        let is_borrowed = |side: &Expr| matches!(side, Expr::Reference(_));
        if is_comparison && is_borrowed(left) != is_borrowed(right) {
            let message = "比較のために `&` を付けています。反対側に `*` を付けてください。";
            violations.push(file.violation_at(comparison.op.span(), message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn values_are_compared_and_not_references() {
        let code = r"
            fn f() {
                a == &b;
                &a != b;
                *a == b;
                &a == &b;
                *a == &b[1..];
                **a == b[1..];
                text + &b;
            }
        ";
        assert_eq!(sample_report::lines(code, "borrowed-comparison"), [2, 3, 6]);
    }
}
