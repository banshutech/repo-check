use crate::escape;
use crate::syntax::{ParsedFile, tokens};
use crate::violation::Violation;
use proc_macro2::LineColumn;
use repository::LineNumber;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let literals = tokens::literals(file.tokens.clone());
    let mut violations = Vec::new();
    for (index, line) in file.text.lines().enumerate() {
        if let Some(space) = line
            .chars()
            .last()
            .filter(|last| matches!(last, ' ' | '\t'))
        {
            let number = LineNumber::from_index(index);
            let line_end = LineColumn {
                line: number.get(),
                column: line.chars().count(),
            };
            let advice = escape::advise(space, tokens::literal_at(&literals, line_end));
            let message = format!("行末に空白があります。{advice}");
            violations.push(file.violation_on_line(number, &message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn text_has_no_trailing_space_either() {
        let code = "\nconst A: &str = \"a \nb\\x20\nc\";\n";
        assert_eq!(sample_report::lines(code, "trailing-space"), [2]);
    }

    #[test]
    fn a_shebang_has_no_trailing_space_either() {
        let code = "#!/usr/bin/env run \nfn main() {}\n";
        assert_eq!(sample_report::lines(code, "trailing-space"), [1]);
    }

    #[test]
    fn only_text_is_told_to_use_an_escape() {
        let advice = |code: &str| {
            let message = sample_report::messages(code, "trailing-space").concat();
            message.replace("行末に空白があります。", "")
        };
        assert_eq!(advice("fn f() { \n}\n"), "削除してください。");
        assert_eq!(advice("const A: &str = \"é\"; \n"), "削除してください。");
        assert_eq!(
            advice("const A: &str = \"é \nb\";\n"),
            "削除するか、`\\x20` と書いてください。"
        );
        assert_eq!(
            advice("const A: &str = \"a\t\nb\";\n"),
            "削除するか、`\\t` と書いてください。"
        );
        assert_eq!(
            advice("const A: &str = r\"a \nb\";\n"),
            "削除するか、通常の文字列に変えて `\\x20` と書いてください。"
        );
    }
}
