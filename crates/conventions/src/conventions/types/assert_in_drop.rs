use crate::syntax::{ParsedFile, impls};
use crate::violation::Violation;
use syn::visit::Visit;
use syn::{ExprConst, Ident, Macro};

const ASSERTIONS: &[&str] = &[
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
];

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for block in &file.nodes.impls {
        if !impls::implements(block, "Drop") {
            continue;
        }
        let mut macros = RunMacros::default();
        macros.visit_item_impl(block);
        for name in macros.names {
            let is_assertion = ASSERTIONS.iter().any(|assertion| name == assertion);
            if is_assertion && !file.is_test_code(name.span()) {
                let message = format!(
                    "`drop` の中でパニックする可能性があります。`{name}!` をログ出力に変更してください。"
                );
                violations.push(file.violation_at(name.span(), &message));
            }
        }
    }
    violations
}

#[derive(Default)]
struct RunMacros<'ast> {
    names: Vec<&'ast Ident>,
}

impl<'ast> Visit<'ast> for RunMacros<'ast> {
    fn visit_macro(&mut self, call: &'ast Macro) {
        let last = call.path.segments.last();
        self.names.extend(last.map(|segment| &segment.ident));
    }

    fn visit_expr_const(&mut self, _: &'ast ExprConst) {}
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn only_drop_outside_tests_must_not_assert() {
        let code = r"
            impl Drop for A { fn drop(&mut self) { assert!(self.done); } }
            impl Drop for B { fn drop(&mut self) { if self.open { debug_assert_eq!(self.count, 0); } } }
            impl A { fn close(&self) { assert!(self.done); } }
            #[cfg(test)]
            impl Drop for Mock { fn drop(&mut self) { assert!(self.done); } }
        ";
        assert_eq!(sample_report::lines(code, "assert-in-drop"), [1, 2]);
    }

    #[test]
    fn only_assertions_that_run_can_panic() {
        let code = r"
            impl Drop for A {
                fn drop(&mut self) {
                    const { assert!(size_of::<u8>() == 1) };
                    self.assert = 0;
                    log::warn!(self.assert);
                }
            }
        ";
        assert_eq!(sample_report::lines(code, "assert-in-drop"), [0; 0]);
    }
}
