use crate::syntax::{Nodes, ParsedFile};
use crate::violation::Violation;
use syn::visit::Visit;
use syn::{Expr, ExprMethodCall};

const ADAPTERS: &[&str] = &[
    "chain",
    "cloned",
    "copied",
    "cycle",
    "enumerate",
    "filter",
    "filter_map",
    "flat_map",
    "flatten",
    "fuse",
    "inspect",
    "map",
    "map_while",
    "peekable",
    "rev",
    "scan",
    "skip",
    "skip_while",
    "step_by",
    "take",
    "take_while",
    "zip",
];

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for item in &file.nodes.for_loops {
        let mut header = Nodes::default();
        header.visit_expr(&item.expr);
        let mut adapters = header.method_calls;
        adapters.retain(|call| is_adapter(call));
        if adapters.len() > 1 || adapters.iter().any(|call| takes_closure(call)) {
            let message = "`for` の行でイテレータを組み立てています。先に変数へ代入してください。";
            violations.push(file.violation_at(item.for_token.span, message));
        }
    }
    violations
}

fn is_adapter(call: &ExprMethodCall) -> bool {
    let is_take_of_option = call.method == "take" && call.args.is_empty();
    ADAPTERS.iter().any(|adapter| call.method == adapter) && !is_take_of_option
}

fn takes_closure(call: &ExprMethodCall) -> bool {
    call.args.iter().any(|arg| matches!(arg, Expr::Closure(_)))
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn a_header_holds_one_adapter_at_most() {
        let code = r"
            fn f() {
                for x in items.iter().enumerate() {}
                for x in items.iter().skip(1).rev() {}
                for x in items.iter().filter(|x| x.ok) {}
                for x in flags(a | b) {}
                for x in &mut items.iter().skip(1).rev() {}
                for x in items { for y in x.iter().map(|y| y) {} }
            }
        ";
        assert_eq!(
            sample_report::lines(code, "chain-in-for-header"),
            [3, 4, 6, 7]
        );
    }

    #[test]
    fn adapters_inside_arguments_are_counted() {
        let code = r"
            fn f() {
                for x in items.iter().zip(others.iter().rev()) {}
                for x in items.iter().zip(others) {}
            }
        ";
        assert_eq!(sample_report::lines(code, "chain-in-for-header"), [2]);
    }

    #[test]
    fn other_calls_do_not_build_an_iterator() {
        let code = r"
            fn f() {
                for x in load().unwrap_or_else(|_| Vec::new()) {}
                for x in queue.take().into_iter().rev() {}
                for x in queue.into_iter().take(1).rev() {}
            }
        ";
        assert_eq!(sample_report::lines(code, "chain-in-for-header"), [4]);
    }
}
