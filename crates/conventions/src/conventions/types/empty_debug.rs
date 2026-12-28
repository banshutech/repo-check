use crate::syntax::{Function, ParsedFile, impls, tokens};
use crate::violation::Violation;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for block in &file.nodes.impls {
        if !impls::implements(block, "Debug") {
            continue;
        }
        for method in Function::list_in(block) {
            if prints_nothing(&method) {
                let message = "`Debug` が何も出力しません。型名を出力してください。";
                violations.push(file.violation_at(block.impl_token.span, message));
            }
        }
    }
    violations
}

fn prints_nothing(method: &Function<'_>) -> bool {
    let body = method.body.map(tokens::compact_text).unwrap_or_default();
    let formatter = method.named_parameters().into_iter().next();
    let is_used =
        formatter.is_some_and(|formatter| tokens::count_ident(&method.body, &formatter.name) > 0);
    !is_used && body.contains("Ok(())")
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn debug_always_prints_something() {
        let code = r#"
            impl Debug for A { fn fmt(&self, f: &mut Formatter<'_>) -> Result { Ok(()) } }
            impl Debug for D { fn fmt(&self, f: &mut Formatter<'_>) -> Result { f.write_str("D") } }
            impl Debug for E { fn fmt(&self, _: &mut Formatter<'_>) -> Result { return Ok(()); } }
            impl Debug for G { fn fmt(&self, f: &mut Formatter<'_>) -> Result { f.write_str("G")?; Ok(()) } }
        "#;
        assert_eq!(sample_report::lines(code, "empty-debug"), [1, 3]);
    }

    #[test]
    fn a_type_without_values_has_nothing_to_print() {
        let code = r"
            enum Never {}
            impl Debug for Never { fn fmt(&self, _: &mut Formatter<'_>) -> Result { match *self {} } }
        ";
        assert_eq!(sample_report::lines(code, "empty-debug"), [0; 0]);
    }
}
