use crate::syntax::{ParsedFile, rust_path, tokens};
use crate::violation::Violation;
use repository::{Manifest, Repository, file_names};
use std::path::Path;
use syn::spanned::Spanned;
use syn::{LitStr, Macro};
use toml::Value;

pub fn check_file(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for call in &file.nodes.macro_calls {
        if rust_path::last_name_is(&call.path, "include") && includes_unchecked_file(call) {
            let message =
                "`.rs` 以外のファイルを `include!` しています。`.rs` ファイルに移動してください。";
            violations.push(file.violation_at(call.path.span(), message));
        }
    }
    violations
}

fn includes_unchecked_file(call: &Macro) -> bool {
    let texts = tokens::literals(call.tokens.clone()).into_iter();
    let texts = texts.filter_map(|text| syn::parse_str::<LitStr>(&text.to_string()).ok());
    let texts: Vec<String> = texts.map(|text| text.value()).collect();
    let is_rust = texts
        .last()
        .is_some_and(|path| file_names::is_rust(Path::new(path)));
    let names_only_variables = tokens::count_ident(&call.tokens, "env") == texts.len();
    let is_in_out_dir = texts.iter().any(|text| text == "OUT_DIR");
    !is_rust && !names_only_variables && !is_in_out_dir
}

pub fn check_repository(repository: &Repository) -> Vec<Violation> {
    let manifests = repository.manifests.iter();
    manifests.flat_map(check_targets).collect()
}

fn check_targets(manifest: &Manifest) -> Vec<Violation> {
    let mut violations = Vec::new();
    let is_other = |path: Option<&Value>| {
        let path = path.and_then(Value::as_str);
        path.is_some_and(|path| !file_names::is_rust(Path::new(path)))
    };
    let mut report = |line| {
        let message =
            "ターゲットが `.rs` ファイルではありません。`.rs` ファイルを指定してください。";
        violations.push(Violation::on_line(&manifest.file.path, line, message));
    };
    let script = manifest
        .package_table()
        .and_then(|package| package.get("build"));
    if is_other(script) {
        report(manifest.file.line_of(&["package", "build"]));
    }
    for target in manifest.all_target_tables() {
        if is_other(target.table.get("path")) {
            report(target.line(manifest, "path"));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn only_rust_files_and_generated_files_are_included() {
        let code = r#"
            include!("sum.in");
            include!("sum.rs");
            include!(r"sum.rs");
            include!(concat!(env!("OUT_DIR"), "/made.rs"));
            include!(env!("BINDINGS"));
            include!(concat!(env!("OUT_DIR"), "/made.txt"));
            const TEXT: &str = include_str!("sum.txt");
            include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/sum.rs"));
        "#;
        let found = sample_report::lines(code, "code-outside-rs-file");
        assert_eq!(found, [1]);
    }

    #[test]
    fn every_target_is_a_rust_file() {
        let example = r#"
            # file: Cargo.toml
            [package]
            name = "a"
            build = "build.txt"
            [lib]
            path = "src/lib.txt"
            [[bin]]
            name = "b"
            path = "src/b.rs"
            [[bin]]
            name = "c"
            path = "src/c.txt"
        "#;
        let places = sample_report::places(example, "code-outside-rs-file");
        assert_eq!(places, ["Cargo.toml:3", "Cargo.toml:5", "Cargo.toml:11"]);
    }
}
