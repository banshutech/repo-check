use crate::manifest_layout::{ManifestLayout, Section};
use crate::text_width;
use crate::violation::Violation;
use repository::{LineNumber, Manifest, Repository};
use toml::{Table, Value};

const INDENT: &str = "    ";

pub fn check(repository: &Repository) -> Vec<Violation> {
    let manifests = repository.manifests.iter();
    manifests.flat_map(check_manifest).collect()
}

fn check_manifest(manifest: &Manifest) -> Vec<Violation> {
    let layout = ManifestLayout::new(&manifest.file.text);
    let mut violations = Vec::new();
    let mut report = |line, message: Option<&str>| {
        let path = &manifest.file.path;
        violations.extend(message.map(|message| Violation::on_line(path, line, message)));
    };
    for (number, line) in layout.lines() {
        let about_layout = || message_about_layout(&layout, number);
        report(number, message_about_any_line(line).or_else(about_layout));
    }
    for value in &layout.multi_line_values {
        let message = message_about_value(layout.texts(value.first, value.last));
        report(value.first, message);
    }
    for section in &layout.sections {
        if should_be_inline(section, &layout) {
            let message = "1行に収まるテーブルです。`名前 = { ... }` と書いてください。";
            report(section.line, Some(message));
        }
    }
    violations
}

fn message_about_any_line(line: &str) -> Option<&'static str> {
    let is_wide = !text_width::fits(line) && !line.starts_with('[') && !holds_only_a_url(line);
    if is_wide && line.contains("= {") {
        Some("1行が100文字を超えています。`[...]` のテーブルに分けてください。")
    } else if is_wide {
        Some("1行が100文字を超えています。改行してください。")
    } else if line.ends_with([' ', '\t']) {
        Some("行末に空白があります。削除してください。")
    } else {
        None
    }
}

fn holds_only_a_url(line: &str) -> bool {
    let words: Vec<&str> = line.split(' ').collect();
    matches!(words.as_slice(), [_, "=", value] if value.contains("://"))
}

fn message_about_layout(layout: &ManifestLayout<'_>, number: LineNumber) -> Option<&'static str> {
    let line = layout.text_of_line(number);
    let is_header = line.trim_start().starts_with('[');
    if layout.is_inside_value(number) || line.starts_with('#') {
        None
    } else if line.is_empty() {
        let is_needed = comes_before_header(layout.after(number));
        (!is_needed).then_some("余分な空行があります。削除してください。")
    } else if line.starts_with([' ', '\t']) {
        Some("行頭に空白があります。削除してください。")
    } else if is_header {
        let has_space = has_blank_line_before(layout.before(number));
        (!has_space).then_some("`[...]` の前に空行がありません。追加してください。")
    } else {
        message_about_key(line)
    }
}

fn comes_before_header(lines: &[&str]) -> bool {
    let mut lines = lines.iter().skip_while(|line| line.starts_with('#'));
    let next = lines.next();
    next.is_some_and(|line| line.trim_start().starts_with('['))
}

fn has_blank_line_before(lines: &[&str]) -> bool {
    let mut before = lines.iter().rev().filter(|line| !line.starts_with('#'));
    before.next().is_none_or(|line| line.is_empty())
}

fn message_about_key(line: &str) -> Option<&'static str> {
    let (_, value) = line.split_once('=')?;
    let is_bare = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_');
    let mut quotes = ['"', '\''].iter();
    let has_needless_quotes = quotes.any(|quote| {
        let quoted = line.strip_prefix(*quote);
        let name = quoted.and_then(|rest| rest.split_once(*quote));
        name.is_some_and(|(name, _)| name.chars().all(is_bare))
    });
    let is_one_line_text = value.trim_start().starts_with('"') && !value.contains("\"\"\"");
    if has_needless_quotes {
        Some("キーに不要な引用符があります。削除してください。")
    } else if !has_even_spaces(line) {
        Some("`=` の前後の空白が1つではありません。1つにしてください。")
    } else if is_one_line_text && value.replace("\\\\", "").contains("\\n") {
        Some("文字列に `\\n` があります。`\"\"\"` で囲んで改行してください。")
    } else {
        None
    }
}

fn has_even_spaces(line: &str) -> bool {
    let code = without_strings(line);
    let code = code.split('#').next().unwrap_or_default();
    let parts: Vec<&str> = code.split('=').collect();
    parts.windows(2).all(|pair| {
        let is_even_before = pair[0].ends_with(' ') && !pair[0].ends_with("  ");
        let is_even_after = pair[1].starts_with(' ') && !pair[1].starts_with("  ");
        is_even_before && is_even_after
    })
}

fn without_strings(line: &str) -> String {
    let mut quote = None;
    let mut code = String::new();
    for letter in line.replace(r"\\", "").replace(r#"\""#, "").chars() {
        if quote.is_none() && matches!(letter, '"' | '\'') {
            quote = Some(letter);
            code.push('_');
        } else if quote == Some(letter) {
            quote = None;
        } else if quote.is_none() {
            code.push(letter);
        }
    }
    code
}

fn message_about_value(lines: &[&str]) -> Option<&'static str> {
    let (first, rest) = lines.split_first()?;
    let (last, items) = rest.split_last()?;
    if first.contains("\"\"\"") || first.contains("'''") {
        return None;
    }
    if first.contains("= {") {
        return Some(
            "テーブルが複数行に分かれています。1行で書くか、`[...]` のテーブルに分けてください。",
        );
    }
    let is_block = first.ends_with('[') && last.starts_with(']');
    if !is_block || !items.iter().all(|line| is_one_item(line)) {
        return Some(
            "配列の書き方が違います。要素を4文字下げて1行に1つずつ書き、末尾に `,` を付けてください。",
        );
    }
    let has_comment = items.iter().any(|line| line.contains('#'));
    let items: Vec<&str> = items.iter().map(|line| line.trim()).collect();
    let one_line = format!("{first}{}{last}", items.join(" ").trim_end_matches(','));
    let fits = text_width::fits(&one_line) && !has_comment;
    fits.then_some("1行に収まる配列です。1行で書いてください。")
}

fn is_one_item(line: &str) -> bool {
    let Some(item) = line.strip_prefix(INDENT) else {
        return false;
    };
    let table: Option<Table> = format!("x = [\n{item}\n]").parse().ok();
    let count = table.and_then(|table| table.get("x").and_then(Value::as_array).map(Vec::len));
    let has_comma = item
        .split(" #")
        .next()
        .is_some_and(|item| item.ends_with(','));
    let is_comment = item.starts_with('#');
    is_comment || (!item.starts_with(' ') && has_comma && count == Some(1))
}

fn should_be_inline(section: &Section, layout: &ManifestLayout<'_>) -> bool {
    let Some((parent, name)) = section.name.rsplit_once('.') else {
        return false;
    };
    let Some(last_key) = section.keys.last() else {
        return false;
    };
    let lines = layout.texts(section.line, last_key.line);
    let is_open =
        |line: &&str| line.ends_with('[') || line.contains("\"\"\"") || line.contains('#');
    let one_line = format!("{name} = {{ {} }}", lines[1..].join(", "));
    parent.ends_with("dependencies") && !lines.iter().any(is_open) && text_width::fits(&one_line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use repository::TextFile;

    fn lines(text: &str) -> Vec<usize> {
        let file = TextFile::new("Cargo.toml", text);
        let violations = check(&Repository::from_files(vec![file])).into_iter();
        violations.map(|violation| violation.line.get()).collect()
    }

    #[test]
    fn a_tidy_manifest_has_no_violations() {
        let text = r#"[package]
name = "a"
# note
description = """
First.

  Second."""

# note
[[bin]]
name = "b"
path = "b.rs"

[features]
long = [
    "a-very-long-feature-name-that-does-not-fit-on-one-line",
    "a-very-long-feature-name-that-does-not-fit-on-one-line-either",
]
"a+b" = []
"a=b" = []

[target.'cfg(unix)'.dependencies]
libc = { version = "1", features = ["std"] }
path = "a\\new = b"

[target.'cfg(any(target_os = "linux", target_os = "macos", target_os = "windows", target_os = "ios"))'.dependencies]
libc = "1"

[target.'cfg(any(unix, windows))'.dependencies.a-crate-with-a-long-name-that-needs-its-own-table]
features = ["one", "two", "three"]
version = "1"
"#;
        assert_eq!(lines(text), [0; 0]);
    }

    #[test]
    fn every_convention_is_checked() {
        let text = r#"[package]

name = "a"
  version = "1"
license="MIT"
"edition" = "2024"
description = "a\nb"
[features]
a = [
    "b",
]
"#;
        assert_eq!(lines(text), [2, 4, 5, 6, 7, 8, 9]);
        let table = "[dependencies]\na = { version=\"1\" }\n\n[dependencies.b]\nversion = \"1\"\n";
        assert_eq!(lines(table), [2, 4]);
        assert_eq!(lines("[a]\n\n  [b]\n"), [3]);
        assert_eq!(lines("[a]\nb = 1 \n"), [2]);
        let long = "x".repeat(60);
        let packed = format!("[features]\na = [\"{long}\",\n  \"{long}\"]\n");
        assert_eq!(lines(&packed), [2]);
        let wide = format!("[dependencies]\na = {{ path = \"{long}{long}\" }}\n");
        assert_eq!(lines(&wide), [2]);
    }

    #[test]
    fn one_blank_line_separates_the_tables() {
        assert_eq!(lines("[a]\nb = 1\n\n\n[c]\n"), [3]);
        assert_eq!(lines("[a]\nb = 1\n\n# note\n[c]\n"), [0; 0]);
        assert_eq!(lines("[a]\nb = 1\n\n"), [3]);
    }

    #[test]
    fn a_line_with_only_a_url_may_be_long() {
        let url = format!("https://example.com/{}", "x".repeat(100));
        assert_eq!(lines(&format!("[a]\nb = \"{url}\"\n")), [0; 0]);
        assert_eq!(lines(&format!("[a]\nb = {{ git = \"{url}\" }}\n")), [2]);
    }

    #[test]
    fn a_backslash_at_the_end_of_a_text_hides_nothing() {
        let table = r#"a = { path = "C:\\", version="1" }"#;
        assert_eq!(lines(&format!("[dependencies]\n{table}\n")), [2]);
    }

    #[test]
    fn an_inline_table_is_on_one_line() {
        let long = "x".repeat(90);
        let table = format!("a = {{ version = \"1\", features = [\n    \"{long}\",\n] }}");
        assert_eq!(lines(&format!("[dependencies]\n{table}\n")), [2]);
        let table = "a = {\n    version = \"1\",\n}";
        assert_eq!(lines(&format!("[dependencies]\n{table}\n")), [2]);
    }

    #[test]
    fn a_long_array_has_one_item_per_line() {
        let long = format!("    \"{}\",", "x".repeat(60));
        let is_good = |lines: &[&str]| message_about_value(lines).is_none();
        assert!(is_good(&["a = [", &long, &long, "]"]));
        assert!(!is_good(&["a = [", "  \"b\",", &long, &long, "]"]));
        assert!(!is_good(&["a = [", &long, long.trim_end_matches(','), "]"]));
        assert!(!is_good(&["a = [", "    \"b\", \"c\",", &long, &long, "]"]));
        assert!(!is_good(&["a = [", &long, &long, "  ]"]));
        assert!(!is_good(&["a = [", "    \"b\",", "]"]));
    }

    fn fits(text: &str) -> bool {
        let layout = ManifestLayout::new(text);
        let last = layout.sections.last().expect("there is always a section");
        should_be_inline(last, &layout)
    }

    #[test]
    fn only_short_dependency_tables_fit() {
        assert!(fits("[dependencies.a]\nversion = \"1\"\n"));
        assert!(!fits("[features]\na = []\n"));
        assert!(!fits("[profile.release]\nlto = true\n"));
        assert!(!fits("[dependencies.a]\nversion = \"1\" # note\n"));
        assert!(!fits("[dependencies.a]\n# note\nversion = \"1\"\n"));
        assert!(!fits("[dependencies.a] # note\nversion = \"1\"\n"));
        let long = "x".repeat(100);
        assert!(!fits(&format!("[dependencies.a]\nversion = \"{long}\"\n")));
    }
}
