use crate::syntax::{ParsedFile, error_types};
use crate::violation::Violation;
use syn::LitStr;

const PUNCTUATION: &[char] = &['.', ',', ':', ';', '!', '?', '。', '、', '：', '！', '？'];

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for error_case in error_types::list_error_cases(file) {
        let first = error_case
            .message_attribute
            .and_then(|list| list.tokens.into_iter().next());
        let Some(first) = first else {
            continue;
        };
        let span = first.span();
        let Ok(text) = syn::parse2::<LitStr>(first.into()) else {
            continue;
        };
        if starts_with_a_capitalized_word(&text.value()) {
            let message = "エラーメッセージが大文字で始まっています。小文字で始めるか、名前をバッククォートで囲んでください。";
            violations.push(file.violation_at(span, message));
        }
        if text.value().ends_with(PUNCTUATION) {
            violations.push(file.violation_at(
                span,
                "エラーメッセージの末尾に句読点があります。削除してください。",
            ));
        }
    }
    violations
}

fn starts_with_a_capitalized_word(text: &str) -> bool {
    let mut words = text.split(|letter: char| !letter.is_ascii_alphabetic());
    let word = words.next().unwrap_or_default();
    let rest = word.strip_prefix(|first: char| first.is_ascii_uppercase());
    let is_lowercase = |rest: &str| rest.chars().all(|letter| letter.is_ascii_lowercase());
    word == "A" || rest.is_some_and(|rest| !rest.is_empty() && is_lowercase(rest))
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn a_message_is_part_of_a_sentence() {
        let code = r##"
            enum AError {
                #[error("Cannot read {0}")]
                Read(u8),
                #[error("the file is empty.")]
                Empty,
                #[error("is the file empty?")]
                Question,
                #[error("ファイルが空です。")]
                Japanese,
                #[error("HTTP status {0}")]
                Status(u8),
                #[error("{0} is missing")]
                Missing(u8),
                #[error("Couldn't open {0}")]
                Open(u8),
                #[error("Cargo.toml is missing")]
                Manifest,
                #[error("`Cargo.toml` is missing")]
                Quoted,
                #[error("GitHub is down")]
                Service,
                #[error("I/O failed")]
                Io,
                #[error(transparent)]
                Other(io::Error),
            }
        "##;
        assert_eq!(
            sample_report::lines(code, "misformatted-error-message"),
            [2, 4, 6, 8, 14, 16]
        );
    }
}
