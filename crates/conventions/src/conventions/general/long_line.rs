use crate::syntax::{ParsedFile, tokens};
use crate::violation::Violation;
use proc_macro2::{LineColumn, Literal};
use repository::LineNumber;

const LIMIT: usize = 100;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut raw_texts = tokens::literals(file.tokens.clone());
    raw_texts.retain(|literal| tokens::is_raw(literal) && has_line_break(literal));
    let mut violations = Vec::new();
    for (index, line) in file.text.lines().enumerate() {
        if fits(line) {
            continue;
        }
        let number = LineNumber::from_index(index);
        let mut outside = String::new();
        for (column, character) in line.chars().enumerate() {
            let position = LineColumn {
                line: number.get(),
                column,
            };
            if tokens::literal_at(&raw_texts, position).is_none() {
                outside.push(character);
            }
        }
        if !fits(&outside) {
            let message = "1行が100文字を超えています。改行してください。";
            violations.push(file.violation_on_line(number, message));
        }
    }
    violations
}

fn fits(line: &str) -> bool {
    line.chars().count() <= LIMIT
}

fn has_line_break(literal: &Literal) -> bool {
    let span = literal.span();
    span.start().line < span.end().line
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn counts_characters_and_not_bytes() {
        let code = |length: usize| format!("const A: &str = \"{}\";\n", "あ".repeat(length));
        assert_eq!(sample_report::lines(&code(81), "long-line"), [0; 0]);
        assert_eq!(sample_report::lines(&code(82), "long-line"), [1]);
    }

    #[test]
    fn only_the_inside_of_raw_text_may_be_long() {
        let long = "a".repeat(100);
        let inside = format!("const A: &str = r\"{long}\n{long}{long}\n{long}\";\n");
        assert_eq!(sample_report::lines(&inside, "long-line"), [0; 0]);
        let outside = format!("const A: X = f(\"{long}\", r\"\n\", \"{long}\");\n");
        assert_eq!(sample_report::lines(&outside, "long-line"), [1, 2]);
        let one_line = format!("const A: &str = r\"{long}\";\n");
        assert_eq!(sample_report::lines(&one_line, "long-line"), [1]);
    }
}
