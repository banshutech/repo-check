use repository::LineNumber;
use toml::de::{DeTable, DeValue};

pub struct ManifestLayout<'text> {
    pub sections: Vec<Section>,
    pub multi_line_values: Vec<MultiLineValue>,
    lines: Vec<&'text str>,
}

pub struct Section {
    pub name: String,
    pub line: LineNumber,
    pub keys: Vec<Key>,
}

pub struct Key {
    pub name: String,
    pub line: LineNumber,
}

pub struct MultiLineValue {
    pub first: LineNumber,
    pub last: LineNumber,
}

impl<'text> ManifestLayout<'text> {
    pub fn new(text: &'text str) -> Self {
        let mut layout = Self {
            sections: Vec::new(),
            multi_line_values: multi_line_values(text),
            lines: text.lines().collect(),
        };
        layout.sections = layout.find_sections();
        layout
    }

    pub fn lines(&self) -> impl Iterator<Item = (LineNumber, &'text str)> {
        let lines = self.lines.iter().enumerate();
        lines.map(|(index, line)| (LineNumber::from_index(index), *line))
    }

    pub fn text_of_line(&self, number: LineNumber) -> &'text str {
        self.lines[number.index()]
    }

    pub fn before(&self, number: LineNumber) -> &[&'text str] {
        &self.lines[..number.index()]
    }

    pub fn after(&self, number: LineNumber) -> &[&'text str] {
        &self.lines[(number.index() + 1)..]
    }

    pub fn texts(&self, first: LineNumber, last: LineNumber) -> &[&'text str] {
        &self.lines[first.index()..=last.index()]
    }

    pub fn is_inside_value(&self, line: LineNumber) -> bool {
        let mut values = self.multi_line_values.iter();
        values.any(|value| value.first < line && line <= value.last)
    }

    fn find_sections(&self) -> Vec<Section> {
        let new = |name, line| Section {
            name,
            line,
            keys: Vec::new(),
        };
        let mut sections = vec![new(String::new(), LineNumber::FIRST)];
        let code = self
            .lines()
            .filter(|(number, _)| !self.is_inside_value(*number));
        for (number, line) in code {
            if line.trim_start().starts_with('[') {
                sections.push(new(name_of_header(line), number));
            } else if let Some(name) = key_of(line)
                && let Some(section) = sections.last_mut()
            {
                section.keys.push(Key { name, line: number });
            }
        }
        sections
    }
}

fn key_of(line: &str) -> Option<String> {
    let line = line.trim_start();
    if line.starts_with('#') {
        return None;
    }
    for quote in ['"', '\''] {
        if let Some(rest) = line.strip_prefix(quote) {
            let (name, _) = rest.split_once(quote)?;
            return Some(name.to_owned());
        }
    }
    let (key, _) = line.split_once('=')?;
    let name = key.split('.').next()?;
    Some(name.trim().to_owned())
}

fn name_of_header(line: &str) -> String {
    let name = line.trim_start().trim_start_matches('[');
    let name = name.split(']').next().unwrap_or_default();
    name.trim().to_owned()
}

fn multi_line_values(text: &str) -> Vec<MultiLineValue> {
    let mut found = Vec::new();
    if let Ok(table) = DeTable::parse(text) {
        collect_values(table.get_ref(), text, &mut found);
    }
    found
}

fn collect_values(table: &DeTable<'_>, text: &str, found: &mut Vec<MultiLineValue>) {
    for (key, value) in table {
        if let DeValue::Table(inner) = value.get_ref()
            && !is_inline(text, value.span().start)
        {
            collect_values(inner, text, found);
        } else if let DeValue::Array(tables) = value.get_ref()
            && is_in_header(text, key.span().start)
        {
            for table in tables {
                if let DeValue::Table(inner) = table.get_ref() {
                    collect_values(inner, text, found);
                }
            }
        } else {
            let first = LineNumber::at_offset(text, value.span().start);
            let last = LineNumber::at_offset(text, value.span().end);
            if first < last {
                found.push(MultiLineValue { first, last });
            }
        }
    }
}

fn is_inline(text: &str, offset: usize) -> bool {
    text.get(offset..).is_some_and(|text| text.starts_with('{'))
}

fn is_in_header(text: &str, offset: usize) -> bool {
    let before = text.get(..offset).unwrap_or_default();
    let line = before.rsplit('\n').next().unwrap_or_default();
    line.trim_start().starts_with('[')
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = r#"[ package ] # [note]
name = "a"
description = """
key = 1
"""

[[bin]]
"quoted.key" = 1
dotted.key = [
    "x = 1",
]
table = { a = [
    "b",
] }
"#;

    #[test]
    fn keys_belong_to_their_section() {
        let layout = ManifestLayout::new(TEXT);
        let names = |section: &Section| -> Vec<String> {
            section.keys.iter().map(|key| key.name.clone()).collect()
        };
        let [top, package, bin] = layout.sections.as_slice() else {
            panic!("there are two headers");
        };
        assert_eq!(names(top), [""; 0]);
        assert_eq!(
            (package.name.as_str(), package.line),
            ("package", LineNumber::FIRST)
        );
        assert_eq!(names(package), ["name", "description"]);
        assert_eq!((bin.name.as_str(), bin.line), ("bin", LineNumber::new(7)));
        assert_eq!(names(bin), ["quoted.key", "dotted", "table"]);
    }

    #[test]
    fn only_the_lines_after_the_first_are_inside_a_value() {
        let layout = ManifestLayout::new(TEXT);
        let inside = layout
            .lines()
            .filter(|(number, _)| layout.is_inside_value(*number));
        let inside: Vec<&str> = inside.map(|(_, line)| line).collect();
        let expected = [
            "key = 1",
            "\"\"\"",
            "    \"x = 1\",",
            "]",
            "    \"b\",",
            "] }",
        ];
        assert_eq!(inside, expected);
    }
}
