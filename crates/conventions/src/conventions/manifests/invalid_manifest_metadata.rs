use crate::violation::Violation;
use repository::{Manifest, Repository, license, toml_values};

const MAX_DESCRIPTION_WIDTH: usize = 80;

pub fn check(repository: &Repository) -> Vec<Violation> {
    let mut violations = Vec::new();
    for manifest in &repository.manifests {
        for section in ["package", "workspace.package"] {
            violations.extend(Metadata { manifest, section }.violations());
        }
    }
    violations
}

struct Metadata<'text> {
    manifest: &'text Manifest,
    section: &'static str,
}

impl Metadata<'_> {
    fn violations(&self) -> Vec<Violation> {
        let checks = [
            ("authors", self.message_about_authors()),
            ("homepage", self.message_about_homepage()),
            ("license", self.message_about_license()),
            ("description", self.message_about_description()),
        ];
        let checks = checks.into_iter();
        let found = checks.filter_map(|(key, message)| {
            let keys: Vec<&str> = self.section.split('.').chain([key]).collect();
            let line = self.manifest.file.line_of(&keys);
            message.map(|message| Violation::on_line(&self.manifest.file.path, line, message))
        });
        found.collect()
    }

    fn text(&self, key: &str) -> Option<&str> {
        self.manifest.file.text_at(self.section, key)
    }

    fn message_about_authors(&self) -> Option<&'static str> {
        let authors = self.manifest.file.table_at(self.section)?.get("authors");
        let authors = toml_values::strings_in(authors);
        let are_good = authors.iter().all(|author| is_valid_author(author));
        let message = "`authors` の形式が違います。`名前 <メールアドレス>` と書いてください。";
        (!are_good).then_some(message)
    }

    fn message_about_homepage(&self) -> Option<&'static str> {
        let homepage = self.text("homepage")?;
        let has_scheme = homepage.starts_with("https://") || homepage.starts_with("http://");
        let mut others = ["repository", "documentation"].into_iter();
        if !has_scheme || homepage.contains(char::is_whitespace) {
            Some("`homepage` が URL ではありません。`https://` から書いてください。")
        } else if others.any(|key| self.text(key) == Some(homepage)) {
            Some("`homepage` が `repository` か `documentation` と同じです。削除してください。")
        } else {
            None
        }
    }

    fn message_about_license(&self) -> Option<&'static str> {
        let is_valid = license::parse(self.text("license")?).is_some();
        let message = "`license` が SPDX の形式ではありません。`MIT` や `GPL-3.0-only` のような識別子で書いてください。";
        (!is_valid).then_some(message)
    }

    fn message_about_description(&self) -> Option<&'static str> {
        let text = self.text("description")?.trim();
        let first_line = text.lines().next().unwrap_or_default();
        let is_wide = |line: &str| line.chars().count() > MAX_DESCRIPTION_WIDTH;
        let name = self.manifest.package_name().unwrap_or_default();
        if !name.is_empty() && first_name(text) == name.replace('_', "-") {
            Some("`description` がパッケージ名で始まっています。パッケージ名を削除してください。")
        } else if text.lines().any(is_wide) {
            Some("`description` に80文字を超える行があります。改行してください。")
        } else if has_two_sentences(first_line) {
            Some("`description` の1行目に複数の文があります。2文目の前で改行してください。")
        } else {
            None
        }
    }
}

fn is_valid_author(text: &str) -> bool {
    let address = text
        .split_once('<')
        .and_then(|(_, rest)| rest.strip_suffix('>'));
    address.is_some_and(|address| address.contains('@'))
}

fn first_name(text: &str) -> String {
    let is_other = |c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_';
    let text = text.trim_start_matches(|c: char| !c.is_alphanumeric());
    let name = text.split(is_other).next().unwrap_or_default();
    name.replace('_', "-")
}

fn has_two_sentences(line: &str) -> bool {
    let japanese_ends = ['。', '！', '？'];
    let is_japanese = line.trim_end_matches(japanese_ends).contains(japanese_ends);
    let words: Vec<&str> = line.split_whitespace().collect();
    let is_english = words.windows(2).any(|pair| {
        let starts_new = pair[1].starts_with(|first: char| first.is_uppercase());
        starts_new && ends_sentence(pair[0])
    });
    is_japanese || is_english
}

fn ends_sentence(word: &str) -> bool {
    let name = word.trim_end_matches(['.', '!', '?']);
    let is_abbreviation = name.contains('.') || name.chars().count() == 1;
    name.len() < word.len() && !is_abbreviation
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_report;

    #[test]
    fn only_the_name_itself_starts_a_description_with_the_name() {
        let is_reported = |name: &str, description: &str| {
            let text = format!("name = \"{name}\"\ndescription = \"{description}\"\n");
            let example = format!("# file: Cargo.toml\n[package]\n{text}");
            !sample_report::places(&example, "invalid-manifest-metadata").is_empty()
        };
        assert!(is_reported("my-tool", "my_tool runs"));
        assert!(is_reported("tool", "`tool` runs") && is_reported("tool", "toolは道具"));
        assert!(!is_reported("json", "JSON parser") && !is_reported("tool", "tool-like"));
        assert!(!is_reported("tool", "道具の tool"));
    }

    #[test]
    fn a_sentence_ends_in_english_and_in_japanese() {
        assert!(has_two_sentences("One. Two.") && has_two_sentences("One! Two?"));
        assert!(has_two_sentences("道具です。便利です。"));
        assert!(!has_two_sentences("道具です。") && !has_two_sentences("One."));
        assert!(!has_two_sentences("Runs tools, e.g. Git"));
        assert!(!has_two_sentences("Finds books by D. Knuth"));
    }

    #[test]
    fn checks_the_format_of_each_value() {
        let example = r#"
            # file: a/Cargo.toml
            [package]
            name = "my-tool"
            authors = ["me@example.com"]
            homepage = "example.com"
            license = "My License"
            description = "my_tool is a tool"
            # file: b/Cargo.toml
            [package]
            name = "b"
            authors = ["Me <me@example.com>", "<list@example.com>"]
            homepage = "https://example.com/"
            license = "MIT/Apache-2.0"
            description = "Runs tools, e.g. Git."
            # file: c/Cargo.toml
            [workspace.package]
            license = "LicenseRef-Internal"
            homepage = "https://example.com/c"
            repository = "https://example.com/c"
            description = "One. Two."
        "#;
        let found = sample_report::places(example, "invalid-manifest-metadata");
        let expected = [
            "a/Cargo.toml:3",
            "a/Cargo.toml:4",
            "a/Cargo.toml:5",
            "a/Cargo.toml:6",
            "c/Cargo.toml:3",
            "c/Cargo.toml:5",
        ];
        assert_eq!(found, expected);
        let long = "x".repeat(81);
        let example = format!("# file: Cargo.toml\n[package]\ndescription = \"{long}\"\n");
        let found = sample_report::places(&example, "invalid-manifest-metadata");
        assert_eq!(found, ["Cargo.toml:2"]);
    }
}
