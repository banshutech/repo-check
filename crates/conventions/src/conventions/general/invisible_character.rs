use crate::escape;
use crate::syntax::{ParsedFile, tokens};
use crate::violation::Violation;
use proc_macro2::LineColumn;
use std::ops::RangeInclusive;

const INVISIBLE: &[RangeInclusive<char>] = &[
    '\u{0}'..='\u{9}',
    '\u{b}'..='\u{c}',
    '\u{e}'..='\u{1f}',
    '\u{7f}'..='\u{a0}',
    '\u{ad}'..='\u{ad}',
    '\u{34f}'..='\u{34f}',
    '\u{61c}'..='\u{61c}',
    '\u{115f}'..='\u{1160}',
    '\u{1680}'..='\u{1680}',
    '\u{17b4}'..='\u{17b5}',
    '\u{180b}'..='\u{180f}',
    '\u{2000}'..='\u{200f}',
    '\u{2028}'..='\u{202f}',
    '\u{205f}'..='\u{206f}',
    '\u{2800}'..='\u{2800}',
    '\u{3164}'..='\u{3164}',
    '\u{feff}'..='\u{feff}',
    '\u{ffa0}'..='\u{ffa0}',
    '\u{fff0}'..='\u{fffb}',
    '\u{1bca0}'..='\u{1bca3}',
    '\u{1d173}'..='\u{1d17a}',
    '\u{e0000}'..='\u{e00ff}',
    '\u{e01f0}'..='\u{e0fff}',
];

const EMOJI: &[RangeInclusive<char>] = &[
    '\u{a9}'..='\u{a9}',
    '\u{ae}'..='\u{ae}',
    '\u{203c}'..='\u{2bff}',
    '\u{3030}'..='\u{3030}',
    '\u{303d}'..='\u{303d}',
    '\u{3297}'..='\u{3299}',
    '\u{1f000}'..='\u{1faff}',
];

const VARIATION_SELECTORS: &[RangeInclusive<char>] =
    &['\u{fe00}'..='\u{fe0f}', '\u{e0100}'..='\u{e01ef}'];

const EMOJI_JOINER: char = '\u{200d}';

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let literals = tokens::literals(file.tokens.clone());
    let mut violations = Vec::new();
    for (index, line) in file.text.lines().enumerate() {
        for (column, character) in find_invisible(line) {
            let position = LineColumn {
                line: index + 1,
                column,
            };
            let literal = tokens::literal_at(&literals, position);
            let is_line_end = column + 1 == line.chars().count();
            let is_plain_tab = character == '\t' && (literal.is_none() || is_line_end);
            if !is_plain_tab {
                let advice = escape::advise(character, literal);
                let message = format!("見えない文字があります。{advice}");
                violations.push(file.violation_at_position(position, &message));
            }
        }
    }
    violations
}

fn find_invisible(line: &str) -> Vec<(usize, char)> {
    let mut found = Vec::new();
    let mut shown = None;
    let mut is_selected = false;
    for (column, character) in line.chars().enumerate() {
        let follows_emoji = shown.is_some_and(|shown| is_in(EMOJI, shown));
        if is_in(VARIATION_SELECTORS, character) {
            if shown.is_none() || is_selected {
                found.push((column, character));
            }
            is_selected = true;
        } else if is_in(INVISIBLE, character) {
            if !(character == EMOJI_JOINER && follows_emoji) {
                found.push((column, character));
            }
            shown = None;
        } else {
            shown = Some(character);
            is_selected = false;
        }
    }
    found
}

fn is_in(ranges: &[RangeInclusive<char>], character: char) -> bool {
    ranges.iter().any(|range| range.contains(&character))
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    const ID: &str = "invisible-character";

    fn message_for(text: &str) -> String {
        sample_report::messages(&format!("const A: &str = {text};\n"), ID).concat()
    }

    #[test]
    fn invisible_characters_are_written_as_escapes() {
        assert!(message_for("\"é\u{200d}b\"").contains("削除するか、`\\u{200D}`"));
        assert!(message_for("\"10\u{a0}km\"").contains("削除するか、`\\u{A0}`"));
        assert!(message_for("\"a\tb\"").contains("削除するか、`\\t`"));
        assert!(message_for("r\"a\tb\"").contains("通常の文字列に変えて `\\t`"));
        for hidden in ['\u{feff}', '\u{2800}', '\u{fff9}', '\u{1bca0}', '\u{1d173}'] {
            assert_ne!(message_for(&format!("\"a{hidden}b\"")), "", "{hidden:?}");
        }
        assert_eq!(message_for("\"\\u{200D} 日本語\u{3000}\""), "");
    }

    #[test]
    fn a_part_of_an_emoji_is_visible() {
        for emoji in [
            "⚠\u{fe0f}",
            "👨\u{200d}👩",
            "❤\u{fe0f}\u{200d}🔥",
            "㊙\u{fe0f}",
            "1\u{fe0f}",
            "葛\u{e0100}城",
        ] {
            assert_eq!(message_for(&format!("\"{emoji}\"")), "", "{emoji}");
        }
        for text in [
            "a\u{fe0f}\u{fe0f}",
            "a\u{200d}",
            "👨\u{200d}\u{200d}",
            "👨\u{200b}",
        ] {
            assert_ne!(message_for(&format!("\"{text}\"")), "", "{text:?}");
        }
    }

    #[test]
    fn comments_and_code_hide_nothing_either() {
        let code = [
            "// SAFETY: a\u{202e}b\n",
            "unsafe impl Send for S {}\n",
            "#[derive(clap::Parser)]\n",
            "struct Options {\n",
            "\t/// The\u{200b} port.\n",
            "\tport: u16,\n",
            "}\n",
            "fn f()\u{200e} {}\n",
        ];
        let code = code.concat();
        assert_eq!(sample_report::lines(&code, ID), [1, 5, 8]);
        let found = sample_report::messages(&code, ID);
        assert!(
            found
                .iter()
                .all(|text| text.ends_with("。削除してください。")),
            "{found:?}"
        );
    }
}
