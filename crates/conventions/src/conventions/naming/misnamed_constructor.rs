use crate::syntax::{Function, Owner, ParsedFile};
use crate::violation::Violation;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for function in file.nodes.functions_outside_trait_impls() {
        let name = function.name();
        if let Some(wanted) = expected_name(&function, &name) {
            let message =
                format!("`{name}` は規約に合わない名前です。`{wanted}` に変更してください。");
            violations.push(file.violation_at(function.signature.ident.span(), &message));
        }
    }
    violations
}

fn expected_name(function: &Function<'_>, name: &str) -> Option<String> {
    let is_associated = !matches!(function.owner, Owner::Module);
    let is_new = name == "new" || (name.starts_with("new_") && function.returns_self());
    let is_fallible = function.is_fallible();
    let with = match name.strip_prefix("try_") {
        Some(plain) if is_fallible => plain,
        Some(_) | None => name,
    };
    let is_with = with.starts_with("with_") && function.returns_self();
    if !is_associated || function.signature.receiver().is_some() || !(is_new || is_with) {
        return None;
    }
    let plain = if is_with {
        format!("new_{with}")
    } else {
        name.to_owned()
    };
    let wanted = if is_fallible {
        format!("try_{plain}")
    } else {
        plain
    };
    (wanted != name).then_some(wanted)
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn constructors_are_called_new_or_try_new() {
        let code = r"
            impl S {
                fn new() -> Result<Self, E> { f() }
                fn new_with_size(size: u8) -> io::Result<S> { f() }
                fn with_size(size: u8) -> Self { f() }
                fn try_new() -> Result<Self, E> { f() }
                fn with_color(self, color: u8) -> Self { f() }
                fn with_lock(run: fn()) { f() }
                fn open() -> Result<Self, E> { f() }
                fn new_id() -> Result<u8, E> { f() }
                fn with_text() -> io::S { f() }
                fn try_with_room() -> Result<Self, E> { f() }
            }
            impl MyResult<u8> {
                fn new() -> MyResult<u8> { f() }
            }
            impl T for S {
                fn new() -> Result<Self, E> { f() }
            }
            fn new() -> Result<S, E> { f() }
            #[cfg(test)]
            impl S { fn with_sample() -> Self { f() } }
        ";
        let found = sample_report::messages(code, "misnamed-constructor");
        assert_eq!(found.len(), 5, "{found:?}");
        assert!(found[0].contains("。`try_new`"), "{}", found[0]);
        assert!(found[1].contains("。`try_new_with_size`"), "{}", found[1]);
        assert!(found[2].contains("。`new_with_size`"), "{}", found[2]);
        assert!(found[3].contains("。`try_new_with_room`"), "{}", found[3]);
        assert!(found[4].contains("。`new_with_sample`"), "{}", found[4]);
    }
}
