#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sample {
    pub path: String,
    pub text: String,
}

#[must_use]
pub fn parse_files(text: &str) -> Vec<Sample> {
    let mut files = vec![Sample {
        path: "src/lib.rs".to_owned(),
        text: String::new(),
    }];
    for line in unindent(text).lines() {
        let rust_header = line.strip_prefix("// file: ");
        let header = rust_header.or_else(|| line.strip_prefix("# file: "));
        if let Some(path) = header {
            files.push(Sample {
                path: path.to_owned(),
                text: String::new(),
            });
        } else if let Some(file) = files.last_mut() {
            file.text.push_str(line);
            file.text.push('\n');
        }
    }
    if files.len() > 1 && files[0].text.is_empty() {
        files.remove(0);
    }
    files
}

#[must_use]
pub fn unindent(text: &str) -> String {
    if !text.starts_with("\n ") {
        return text.to_owned();
    }
    let text = text.trim_start_matches('\n');
    let indent = text.len() - text.trim_start_matches(' ').len();
    let lines: Vec<&str> = text
        .lines()
        .map(|line| line.get(indent..).unwrap_or(""))
        .collect();
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headers_start_new_files() {
        let files = parse_files("\n    // file: a.rs\n    fn a() {}\n    # file: Cargo.toml\n");
        let paths: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
        assert_eq!(paths, ["a.rs", "Cargo.toml"]);
        assert_eq!(files[0].text, "fn a() {}\n");
    }

    #[test]
    fn text_without_headers_is_the_library_root() {
        let files = parse_files("fn a() {}\n");
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, "src/lib.rs");
    }
}
