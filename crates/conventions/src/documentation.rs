use crate::conventions;
use crate::sample_report;

const DOCUMENT: &str = include_str!("../../../docs/rust-conventions.md");

struct Section {
    id: &'static str,
    summary: &'static str,
    bad: &'static str,
    good: &'static str,
}

fn sections() -> Vec<Section> {
    DOCUMENT.split("\n### ").skip(1).map(section).collect()
}

fn section(text: &'static str) -> Section {
    let mut lines = text.lines().filter(|line| !line.is_empty());
    let id = lines.next().expect("the section has a title");
    Section {
        id,
        summary: lines.next().expect("the section has a summary"),
        bad: example(text, "悪い例"),
        good: example(text, "良い例"),
    }
}

fn example(text: &'static str, title: &str) -> &'static str {
    let block = text.split_once(&format!("\n{title}:\n\n```"));
    let code = block.and_then(|(_, block)| block.split_once('\n'));
    let code = code.and_then(|(_, code)| code.split_once("```\n"));
    let (code, _) = code.unwrap_or_else(|| panic!("no {title} in {text}"));
    code
}

fn without_markup(text: &str) -> String {
    let text = text.replace("<code>", "`").replace("</code>", "`");
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

#[test]
fn every_convention_has_a_section_and_a_row() {
    let ids: Vec<&str> = conventions::ALL
        .iter()
        .map(|convention| convention.id)
        .collect();
    let sections = sections();
    let documented: Vec<&str> = sections.iter().map(|section| section.id).collect();
    assert_eq!(documented, ids);
    let rows: Vec<&str> = DOCUMENT
        .lines()
        .filter(|line| line.contains("<td>"))
        .collect();
    assert_eq!(rows.len(), ids.len());
    for (row, Section { id, summary, .. }) in rows.iter().zip(&sections) {
        assert!(
            row.contains(&format!("<a href=\"#{id}\"><code>{id}</code></a>")),
            "{row}"
        );
        assert!(
            without_markup(row).contains(&format!("<td>{summary}</td>")),
            "{id}"
        );
    }
}

#[test]
fn bad_examples_break_their_convention() {
    for Section { id, bad, .. } in sections() {
        let entries = sample_report::entries_of(bad, id);
        assert!(!entries.is_empty(), "{id}");
        for entry in entries {
            let message = entry.violation.message;
            let sentences = message.matches('。').count();
            let says_what_to_do = message.ends_with("ください。");
            assert!(sentences == 2 && says_what_to_do, "{id}: {message}");
        }
    }
}

#[test]
fn good_examples_follow_every_convention() {
    for Section { id, good, .. } in sections() {
        assert_eq!(sample_report::all_entries(good), [], "{id}");
    }
}
