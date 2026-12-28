use crate::syntax::{ParsedFile, tokens};
use crate::violation::Violation;
use syn::{Expr, ExprLit, Lit};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for call in &file.nodes.method_calls {
        let is_replace = call.method == "replace" || call.method == "replacen";
        let inserts_value = call.args.get(1).is_some_and(|value| !is_text(value));
        if is_replace && is_text(without_conversion(&call.receiver)) && inserts_value {
            let message =
                "`replace` で文字列リテラルに値を埋め込んでいます。`format!` を使用してください。";
            violations.push(file.violation_at(call.method.span(), message));
        }
    }
    violations
}

fn without_conversion(value: &Expr) -> &Expr {
    if let Expr::MethodCall(call) = value
        && (call.method == "to_owned" || call.method == "to_string")
    {
        return &call.receiver;
    }
    if let Expr::Call(call) = value
        && tokens::compact_text(&*call.func) == "String::from"
        && let Some(text) = call.args.first()
    {
        return text;
    }
    value
}

fn is_text(value: &Expr) -> bool {
    matches!(
        value,
        Expr::Lit(ExprLit {
            lit: Lit::Str(_),
            ..
        })
    )
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn a_literal_is_not_a_template() {
        let code = r#"
            fn f() {
                "hello {name}".replace("{name}", name);
                "a\nb".replace("\n", "\r\n");
                template.replace("{name}", name);
            }
        "#;
        assert_eq!(sample_report::lines(code, "replace-on-literal"), [2]);
    }

    #[test]
    fn a_literal_converted_to_a_string_is_still_a_literal() {
        let code = r#"
            fn f() {
                "hello NAME".to_owned().replace("NAME", name);
                "hello NAME".to_string().replace("NAME", name);
                String::from("hello NAME").replace("NAME", name);
                template.to_owned().replace("NAME", name);
            }
        "#;
        assert_eq!(sample_report::lines(code, "replace-on-literal"), [2, 3, 4]);
    }
}
