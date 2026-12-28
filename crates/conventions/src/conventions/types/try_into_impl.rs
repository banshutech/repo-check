use crate::syntax::{ParsedFile, impls};
use crate::violation::Violation;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for block in &file.nodes.impls {
        if impls::implements(block, "TryInto") {
            let message = "`TryInto` を直接実装しています。`TryFrom` を実装してください。";
            violations.push(file.violation_at(block.impl_token.span, message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn only_try_into_is_reported() {
        let code = r"
            impl TryInto<u8> for Level { type Error = E; fn try_into(self) -> Result<u8, E> { f() } }
            impl TryFrom<Level> for u8 { type Error = E; fn try_from(x: Level) -> Result<u8, E> { f() } }
            impl Into<u16> for Level { fn into(self) -> u16 { f() } }
        ";
        assert_eq!(sample_report::lines(code, "try-into-impl"), [1]);
    }
}
