use crate::syntax::{Nodes, ParsedFile, tokens};
use crate::violation::Violation;
use std::ops::Range;
use syn::spanned::Spanned;
use syn::{BinOp, Block, Expr, ExprIndex, Stmt, UnOp};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for checked in find_checked_code(&file.nodes) {
        for index in &file.nodes.indexes {
            let is_checked = checked
                .indexes
                .contains(&index_text(&index.expr, &index.index));
            if is_checked && is_inside(index, &checked.range) {
                let message = "存在を確認してから添字を使用しています。`let Some(...)` で取り出してください。";
                violations.push(file.violation_at(index.bracket_token.span.open(), message));
            }
        }
    }
    violations
}

struct CheckedCode {
    indexes: Vec<String>,
    range: Range<usize>,
}

fn find_checked_code(nodes: &Nodes<'_>) -> Vec<CheckedCode> {
    let mut found = Vec::new();
    let mut add = |condition: &Expr, result: bool, range: Range<usize>| {
        let indexes = existing_indexes(condition, result);
        found.push(CheckedCode { indexes, range });
    };
    for branch in &nodes.ifs {
        add(&branch.cond, true, branch.then_branch.span().byte_range());
        if let Some((_, other)) = &branch.else_branch {
            add(&branch.cond, false, other.span().byte_range());
        }
    }
    for repeated in &nodes.whiles {
        add(&repeated.cond, true, repeated.body.span().byte_range());
    }
    for block in &nodes.blocks {
        for statement in &block.stmts {
            if let Stmt::Expr(Expr::If(branch), _) = statement
                && leaves(&branch.then_branch)
            {
                let rest = statement.span().byte_range().end..block.span().byte_range().end;
                add(&branch.cond, false, rest);
            }
        }
    }
    found
}

fn leaves(block: &Block) -> bool {
    matches!(
        block.stmts.last(),
        Some(Stmt::Expr(
            Expr::Return(_) | Expr::Break(_) | Expr::Continue(_),
            _
        ))
    )
}

fn existing_indexes(condition: &Expr, result: bool) -> Vec<String> {
    if let Expr::Paren(inner) = condition {
        return existing_indexes(&inner.expr, result);
    }
    if let Expr::Unary(not) = condition
        && matches!(not.op, UnOp::Not(_))
    {
        return existing_indexes(&not.expr, !result);
    }
    if let Expr::Binary(both) = condition {
        let is_true_for_both = result && matches!(both.op, BinOp::And(_));
        let is_false_for_both = !result && matches!(both.op, BinOp::Or(_));
        if is_true_for_both || is_false_for_both {
            let sides = [&both.left, &both.right].into_iter();
            return sides
                .flat_map(|side| existing_indexes(side, result))
                .collect();
        }
    }
    if let Expr::MethodCall(call) = condition {
        if call.method == "is_empty" && !result {
            return vec![format!("{}[0]", tokens::compact_text(&*call.receiver))];
        }
        if call.method == "contains_key"
            && result
            && let Some(key) = call.args.first()
        {
            return vec![index_text(&call.receiver, key)];
        }
    }
    Vec::new()
}

fn index_text(container: &Expr, key: &Expr) -> String {
    let key = tokens::compact_text(key);
    let key = key.trim_start_matches('&');
    format!("{}[{key}]", tokens::compact_text(container))
}

fn is_inside(index: &ExprIndex, range: &Range<usize>) -> bool {
    let index = index.span().byte_range();
    range.start <= index.start && index.end <= range.end
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn a_checked_value_is_taken_by_a_pattern() {
        let code = r"
            fn f() {
                if !items.is_empty() { g(items[0]); }
                if is_ready && map.contains_key(&key) { g(map[&key]); }
                if !items.is_empty() { g(items[1]); }
                if !items.is_empty() { g(others[0]); }
                if (!items.is_empty()) { items[0] = 1; }
                g(items[0]);
            }
        ";
        let found = sample_report::lines(code, "index-after-check");
        assert_eq!(found, [2, 3, 6]);
    }

    #[test]
    fn the_other_branch_knows_the_opposite() {
        let code = r"
            fn f() {
                if items.is_empty() { g(items[0]); } else { h(items[0]); }
                if items.is_empty() || is_done { } else { h(items[0]); }
                if items.is_empty() && is_done { } else { h(items[0]); }
                if !map.contains_key(&key) { } else { h(map[&key]); }
            }
        ";
        let found = sample_report::lines(code, "index-after-check");
        assert_eq!(found, [2, 3, 5]);
    }

    #[test]
    fn a_loop_checks_its_condition_too() {
        let code = r"
            fn f() {
                while !items.is_empty() { g(items[0]); }
                while items.is_empty() { g(items[0]); }
            }
        ";
        assert_eq!(sample_report::lines(code, "index-after-check"), [2]);
    }

    #[test]
    fn code_after_an_early_exit_is_checked() {
        let code = r"
            fn f() {
                if others.is_empty() { log(); }
                if items.is_empty() { return; }
                g(items[0], others[0]);
                for x in list {
                    if x.is_empty() { continue; }
                    g(x[0]);
                }
                g(x[0]);
            }
        ";
        assert_eq!(sample_report::lines(code, "index-after-check"), [4, 7]);
    }
}
