use crate::violation::Violation;
use repository::{LineNumber, Manifest, Repository, TomlFile, toml_values};
use std::ffi::OsStr;
use toml::Value;

const DENY_EXCEPTIONS: &[&str] = &[".deny.exceptions.toml", "deny.exceptions.toml"];

pub fn check(repository: &Repository) -> Vec<Violation> {
    let mut violations = Vec::new();
    for manifest in &repository.manifests {
        violations.extend(check_lints(manifest));
        violations.extend(check_machete_settings(manifest));
    }
    for config in &repository.cargo_configs {
        violations.extend(check_cargo_config(config));
    }
    for path in &repository.paths {
        let name = path.file_name().and_then(OsStr::to_str);
        if name.is_some_and(|name| DENY_EXCEPTIONS.contains(&name)) {
            let message = "ライセンスの例外は禁止です。このファイルを削除してください。";
            violations.push(Violation::on_line(path, LineNumber::FIRST, message));
        }
    }
    violations
}

fn check_lints(manifest: &Manifest) -> Vec<Violation> {
    let mut violations = Vec::new();
    for lint in manifest.lints() {
        if lint.level == Some("allow") {
            let message = format!(
                "`{}` が `allow` になっています。設定を削除し、コードを修正してください。",
                lint.name
            );
            let line = lint.line(manifest);
            violations.push(Violation::on_line(&manifest.file.path, line, &message));
        }
    }
    violations
}

fn check_cargo_config(config: &TomlFile) -> Vec<Violation> {
    let mut violations = Vec::new();
    if config.table.contains_key("include") {
        let message =
            "`include` で読み込む設定は検査できません。このファイルに直接書いてください。";
        let line = config.line_of(&["include"]);
        violations.push(Violation::on_line(&config.path, line, message));
    }
    for Loosening { keys, flag } in find_loosenings(config) {
        let setting = keys.join(".");
        let setting = match flag {
            Some(flag) => format!("`{setting}` の `{flag}`"),
            None => format!("`{setting}`"),
        };
        let message = format!("{setting} は検査を緩める設定です。削除してください。");
        let line = config.line_of(&keys);
        violations.push(Violation::on_line(&config.path, line, &message));
    }
    violations
}

struct Loosening<'text> {
    keys: Vec<&'text str>,
    flag: Option<&'text str>,
}

fn find_loosenings(config: &TomlFile) -> Vec<Loosening<'_>> {
    let entries = |section: &str| config.table_at(section).into_iter().flatten();
    let mut found = Vec::new();
    for (name, _) in entries("alias") {
        if ["clippy", "deny", "fmt", "machete"].contains(&name.as_str()) {
            let keys = vec!["alias", name];
            found.push(Loosening { keys, flag: None });
        }
    }
    for (name, _) in entries("env") {
        if name.starts_with("CLIPPY_") {
            let keys = vec!["env", name];
            found.push(Loosening { keys, flag: None });
        }
    }
    let build = config
        .table_at("build")
        .and_then(|build| build.get("rustflags"));
    if let Some(flag) = build.and_then(find_loosening_flag) {
        let keys = vec!["build", "rustflags"];
        found.push(Loosening {
            keys,
            flag: Some(flag),
        });
    }
    for (target, settings) in entries("target") {
        let flags = settings.get("rustflags");
        if let Some(flag) = flags.and_then(find_loosening_flag) {
            let keys = vec!["target", target, "rustflags"];
            found.push(Loosening {
                keys,
                flag: Some(flag),
            });
        }
    }
    found
}

fn find_loosening_flag(value: &Value) -> Option<&str> {
    let mut flags = toml_values::strings_in(Some(value));
    let words = value.as_str().unwrap_or_default().split_whitespace();
    flags.extend(words);
    let loosening = ["-A", "--allow", "--cap-lints", "--force-warn", "@"];
    flags
        .into_iter()
        .find(|flag| loosening.iter().any(|start| flag.starts_with(start)))
}

fn check_machete_settings(manifest: &Manifest) -> Vec<Violation> {
    let mut violations = Vec::new();
    for table in ["package", "workspace"] {
        let section = format!("{table}.metadata.cargo-machete");
        let settings = manifest.file.table_at(&section);
        if settings.is_some_and(|settings| settings.contains_key("ignored")) {
            let keys = [table, "metadata", "cargo-machete", "ignored"];
            let line = manifest.file.line_of(&keys);
            let message = "未使用の依存を隠す設定です。設定と依存を削除してください。";
            violations.push(Violation::on_line(&manifest.file.path, line, message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn reports_allowed_lints() {
        let example = r#"
            # file: Cargo.toml
            [workspace.lints.rust]
            unused = "allow"
            dead_code = "warn"
            [workspace.lints.clippy]
            float_cmp = { level = "allow", priority = 1 }
            # file: a/Cargo.toml
            [package]
            name = "a"
            [lints]
            workspace = true
            # file: b/Cargo.toml
            [package]
            name = "b"
            [lints.clippy]
            pedantic = "allow"
        "#;
        let places = sample_report::places(example, "loosened-config");
        assert_eq!(places, ["Cargo.toml:2", "Cargo.toml:5", "b/Cargo.toml:4"]);
    }

    #[test]
    fn reports_hidden_unused_dependencies() {
        let example = r#"
            # file: Cargo.toml
            [package]
            name = "a"

            [package.metadata.cargo-machete]
            ignored = ["b"]
            # file: b/Cargo.toml
            [workspace.metadata.cargo-machete]
            ignored = []
            # file: c/Cargo.toml
            [package.metadata.cargo-machete]
            renamed = { xml-rs = "xml" }
        "#;
        let places = sample_report::places(example, "loosened-config");
        assert_eq!(places, ["Cargo.toml:5", "b/Cargo.toml:2"]);
    }

    #[test]
    fn reports_configs_that_loosen_the_tools() {
        let example = r#"
            # file: .cargo/config.toml
            [alias]
            machete = "version"
            xtask = "run"
            [env]
            CLIPPY_ARGS = { value = "", force = true }
            PORT = "1"
            [build]
            rustflags = ["--cfg", "a", "--cap-lints=allow"]
            [target.x]
            rustflags = "-A unused"
            [target.y]
            rustflags = ["-C", "link-arg=-Tlink.x"]
            # file: a/.deny.exceptions.toml
            exceptions = []
            # file: b/.cargo/deny.exceptions.toml
            exceptions = []
        "#;
        assert_eq!(
            sample_report::places(example, "loosened-config"),
            [
                ".cargo/config.toml:2",
                ".cargo/config.toml:5",
                ".cargo/config.toml:8",
                ".cargo/config.toml:10",
                "a/.deny.exceptions.toml:1",
                "b/.cargo/deny.exceptions.toml:1"
            ]
        );
    }

    #[test]
    fn only_the_names_that_cargo_deny_reads_are_reported() {
        let example = "# file: my-deny.exceptions.toml\nexceptions = []\n";
        assert_eq!(sample_report::places(example, "loosened-config"), [""; 0]);
    }

    #[test]
    fn linker_arguments_do_not_loosen_anything() {
        let example = r#"
            # file: .cargo/config.toml
            [build]
            rustflags = ["-C", "link-arg=-Wl,--allow-multiple-definition"]
        "#;
        assert_eq!(sample_report::places(example, "loosened-config"), [""; 0]);
    }

    #[test]
    fn reports_indirect_ways_to_loosen_the_tools() {
        let example = r#"
            # file: .cargo/config.toml
            include = ["more.toml"]
            [build]
            rustflags = ["--force-warn=clippy::unwrap_used"]
            [target.x]
            rustflags = ["@flags.txt"]
        "#;
        assert_eq!(
            sample_report::places(example, "loosened-config"),
            [
                ".cargo/config.toml:1",
                ".cargo/config.toml:3",
                ".cargo/config.toml:5"
            ]
        );
    }
}
