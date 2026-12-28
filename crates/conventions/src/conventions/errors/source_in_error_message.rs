use crate::syntax::{ParsedFile, error_types, tokens};
use crate::violation::Violation;
use proc_macro2::{TokenStream, TokenTree};
use syn::MetaList;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for error_case in error_types::list_error_cases(file) {
        let Some(attribute) = &error_case.message_attribute else {
            continue;
        };
        let owner = error_case.name;
        let message = Message::new(attribute);
        for source in error_types::source_keys(error_case.fields) {
            if !message.shows(&source) {
                continue;
            }
            let advice = if message.has_only_one_value() && error_case.fields.len() == 1 {
                format!(
                    "`{owner}` のメッセージは元のエラーだけです。`#[error(transparent)]` に変更してください。"
                )
            } else {
                format!(
                    "`{owner}` のメッセージに元のエラー `{source}` が含まれています。削除してください。"
                )
            };
            violations.push(file.violation_at(owner.span(), &advice));
        }
    }
    violations
}

struct Message {
    format: String,
    values: Vec<String>,
}

impl Message {
    fn new(attribute: &MetaList) -> Self {
        let tokens: Vec<TokenTree> = attribute.tokens.clone().into_iter().collect();
        let arguments = tokens.split(|token| tokens::is_punct(token, ','));
        let mut arguments = arguments.map(|argument| {
            tokens::compact_text(&argument.iter().cloned().collect::<TokenStream>())
        });
        Self {
            format: arguments.next().unwrap_or_default(),
            values: arguments.collect(),
        }
    }

    fn shows(&self, field: &str) -> bool {
        let format = self.format.replace("{{", "").replace("}}", "");
        let is_index = field.starts_with(|first: char| first.is_ascii_digit());
        let mut values = self.values.iter();
        format.contains(&format!("{{{field}}}"))
            || format.contains(&format!("{{{field}:"))
            || values.any(|value| {
                let value = value
                    .split_once('=')
                    .map_or(value.as_str(), |(_, value)| value);
                value.strip_prefix('.') == Some(field) || (value == field && !is_index)
            })
    }

    fn has_only_one_value(&self) -> bool {
        let text = self.format.trim_matches('"');
        let inside = text
            .strip_prefix('{')
            .and_then(|text| text.strip_suffix('}'));
        inside.is_some_and(|inside| !inside.contains(['{', '}']))
    }
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn finds_sources_by_name_index_marker_and_format_argument() {
        let code = r#"#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("parse {line}: {cause:?}")]
    Parse { line: usize, #[source] cause: ParseError },
    #[error("bad {}", .source)]
    Bad { source: std::io::Error },
    #[error("{{source}} is fine, so is {line}")]
    Fine { line: usize, source: std::io::Error },
    #[error(transparent)]
    Other(#[from] OtherError),
}
"#;
        assert_eq!(
            sample_report::lines(code, "source-in-error-message"),
            [4, 6, 8]
        );
    }

    #[test]
    fn a_part_of_a_source_may_be_shown() {
        let code = r#"#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("a {}", .0.kind())]
    A(#[from] std::io::Error),
    #[error("b {}", .place.source)]
    B { place: Place, source: std::io::Error },
    #[error("c {}", 0)]
    C(#[from] OtherError),
    #[error("d {} {}", source(), .line)]
    D { line: usize, source: std::io::Error },
    #[error("e {reason}", reason = .source)]
    E { source: std::io::Error },
}
"#;
        let found = sample_report::lines(code, "source-in-error-message");
        assert_eq!(found, [12]);
    }

    #[test]
    fn an_error_that_only_wraps_its_source_is_transparent() {
        let code = r#"
            #[derive(Debug, thiserror::Error)]
            pub enum LoadError {
                #[error("{0}")]
                A(#[from] std::io::Error),
                #[error("{}: {}", .line, .source)]
                B { line: usize, source: std::io::Error },
            }
        "#;
        let found = sample_report::messages(code, "source-in-error-message");
        let expected = [
            "`A` のメッセージは元のエラーだけです。`#[error(transparent)]` に変更してください。",
            "`B` のメッセージに元のエラー `source` が含まれています。削除してください。",
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn finds_every_way_thiserror_reads_a_message() {
        let code = r#"#[derive(Debug, thiserror::Error)]
#[error("load failed: {0}")]
pub enum LoadError {
    A(#[from] std::io::Error),
    #[error("b")]
    B(#[from] OtherError),
    #[error("c {}", source)]
    C { source: std::io::Error },
    #[cfg_attr(feature = "std", error("d {source}"))]
    D { source: std::io::Error },
}
"#;
        assert_eq!(
            sample_report::lines(code, "source-in-error-message"),
            [4, 8, 10]
        );
    }
}
