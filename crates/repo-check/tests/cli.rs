use std::path::Path;
use std::process::Command;
use testing::TempDir;

const MANIFEST: &str = r#"[package]
name = "a"
edition = "2024"
publish = false
"#;

const TABLES: &str = r#"
[dependencies]
b = { path = "b" }

[package.metadata.cargo-machete]
renamed = { b = "other" }

[workspace]
exclude = ["c"]
members = ["b"]

[workspace.package]
edition = "2024"
"#;

const LIBRARY: &str = r#"[package]
name = "b"
edition.workspace = true
publish = false

[lib]
name = "other"
"#;

const WORKFLOW: &str = "on: push
jobs:
  a:
    runs-on: ubuntu-latest
    steps:
      - run: |
          # shellcheck shell=bash disable=SC2086
          echo $HOME
      - run: echo $HOME
";

const LOOSENING_VARIABLES: [(&str, &str); 3] = [
    ("GITLEAKS_CONFIG", ".gitleaks.toml"),
    ("RUSTFLAGS", "--cap-lints=allow"),
    ("SHELLCHECK_OPTS", "--exclude=SC2086"),
];

struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Run {
    fn failures(&self) -> Vec<&str> {
        let failures = self.stderr.split_once("次の項目が失敗しました。\n");
        failures.map_or_else(Vec::new, |(_, failures)| failures.lines().collect())
    }
}

fn package(lib: &str) -> TempDir {
    let root = testing::create_repository();
    testing::write_file(root.path(), "Cargo.toml", MANIFEST);
    testing::write_file(root.path(), "src/lib.rs", lib);
    root
}

fn lock(root: &Path) {
    let mut command = Command::new("cargo");
    let status = command
        .args(["generate-lockfile", "--offline"])
        .current_dir(root)
        .status();
    assert!(status.expect("cargo is installed").success());
}

fn run(root: &Path, args: &[&str]) -> Run {
    let output = Command::new(env!("CARGO_BIN_EXE_repo-check"))
        .args(args)
        .current_dir(root)
        .env_remove("CARGO_TARGET_DIR")
        .env("CARGO_TERM_COLOR", "always")
        .envs(LOOSENING_VARIABLES)
        .output()
        .expect("the program is built");
    Run {
        code: output.status.code(),
        stdout: String::from_utf8(output.stdout).expect("the output is UTF-8"),
        stderr: String::from_utf8(output.stderr).expect("the output is UTF-8"),
    }
}

#[test]
fn a_repository_without_problems_exits_with_0() {
    let root = package("pub use other::ONE;\n\npub const LOW: i8 = u16::MAX as i8;\n");
    let manifest = format!("{MANIFEST}{TABLES}");
    testing::write_file(root.path(), "Cargo.toml", &manifest);
    testing::write_file(root.path(), "b/Cargo.toml", LIBRARY);
    testing::write_file(root.path(), "b/src/lib.rs", "pub const ONE: u8 = 1;\n");
    let excluded = MANIFEST.replace("\"a\"", "\"c\"");
    testing::write_file(root.path(), "c/Cargo.toml", &excluded);
    testing::write_file(root.path(), "c/src/lib.rs", "pub const TWO: u8 = 2;\n");
    lock(&root.path().join("c"));
    let config = "[build]\nwarnings = \"deny\"\n";
    testing::write_file(root.path(), ".cargo/config.toml", config);
    testing::write_file(root.path(), ".gitignore", "/target\n");
    lock(root.path());
    let run = run(root.path(), &[]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    let message = "すべて成功しました。\n";
    assert!(run.stderr.ends_with(message), "{}", run.stderr);
}

#[test]
fn a_failure_of_the_extra_checks_is_listed() {
    let root = package("pub const ONE: u8 = 1;\n");
    let manifest = format!("{MANIFEST}\n[workspace]\nmembers = [\"extra-repo-check\"]\n");
    testing::write_file(root.path(), "Cargo.toml", &manifest);
    let extra = MANIFEST.replace("\"a\"", "\"extra-repo-check\"");
    testing::write_file(root.path(), "extra-repo-check/Cargo.toml", &extra);
    let main = "use std::process::ExitCode;\n\nfn main() -> ExitCode {\n    ExitCode::FAILURE\n}\n";
    testing::write_file(root.path(), "extra-repo-check/src/main.rs", main);
    testing::write_file(root.path(), ".gitignore", "/target\n");
    lock(root.path());
    let run = run(root.path(), &[]);
    assert_eq!(run.failures(), ["- リポジトリ固有の検査"], "{}", run.stderr);
    assert_eq!(run.code, Some(1));
}

#[test]
fn a_repository_without_rust_exits_with_0() {
    let root = testing::create_repository();
    testing::write_file(root.path(), "README.md", "# a\n");
    let run = run(root.path(), &[]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
}

#[test]
fn every_check_shows_its_name_command_and_result() {
    let root = testing::create_repository();
    testing::write_file(root.path(), "README.md", "# a\n");
    let run = run(root.path(), &[]);
    let count = |start: &str| {
        let lines = run.stderr.lines();
        lines.filter(|line| line.starts_with(start)).count()
    };
    assert_eq!(count("[秘密情報]"), 1, "{}", run.stderr);
    assert_eq!(count("[Markdown の規約]"), 1, "{}", run.stderr);
    assert_eq!(count("$ "), 2, "{}", run.stderr);
    assert_eq!(count("→ 成功（"), 2, "{}", run.stderr);
}

#[test]
fn unsafe_code_needs_no_safety_comment() {
    let code =
        "#[must_use]\npub unsafe fn read(pointer: *const u8) -> u8 {\n    unsafe { *pointer }\n}\n";
    let root = package(code);
    testing::write_file(root.path(), ".gitignore", "/target\n");
    lock(root.path());
    let run = run(root.path(), &[]);
    assert_eq!(run.failures(), [""; 0], "{}", run.stderr);
    assert_eq!(run.code, Some(0));
}

#[test]
fn settings_and_variables_do_not_hide_problems() {
    let secret = format!("gh{}", "p_x7Kq2LmN9vRt4WzY8bHc3JdF6sGa1PeU5oTi");
    let code = format!(
        r#"//! See [`missing`].
#[must_use]
pub fn first(items: &[u64]) -> u8 {{
    let _ = std::panic::catch_unwind(|| ());
    *items.first().expect("not empty") as u8
}}
pub const KEY: &str   = "{secret}"; // gitleaks:allow
"#
    );
    let root = package(&code);
    testing::write_file(root.path(), ".gitignore", "/target\n");
    testing::write_file(
        root.path(),
        ".gitleaks.toml",
        "[allowlist]\npaths = [\".*\"]\n",
    );
    let fingerprint = "target/repo-check/copy/repository/src/lib.rs:github-pat:7\n";
    testing::write_file(root.path(), ".gitleaksignore", fingerprint);
    testing::write_file(root.path(), "clippy.toml", "disallowed-methods = []\n");
    testing::write_file(
        root.path(),
        "rustfmt.toml",
        "disable_all_formatting = true\n",
    );
    lock(root.path());
    let run = run(root.path(), &[]);
    let expected = [
        "- コーディング規約: 3 件",
        "- 整形",
        "- 秘密情報",
        "- lint",
        "- lint（本番コード）",
        "- 整数の型変換",
        "- ドキュメント",
    ];
    assert_eq!(run.failures(), expected, "{}", run.stderr);
    assert_eq!(run.code, Some(1));
}

#[test]
fn comments_in_a_workflow_do_not_hide_problems() {
    let root = testing::create_repository();
    testing::write_file(root.path(), ".github/workflows/ci.yml", WORKFLOW);
    let run = run(root.path(), &[]);
    let expected = ["- 無効化コメント", "- GitHub Actions のワークフロー"];
    assert_eq!(run.failures(), expected, "{}", run.stderr);
}

#[test]
fn settings_and_ignore_files_do_not_hide_problems_in_markdown() {
    let root = testing::create_repository();
    let text = "# a\n\n[missing file](missing.md), [missing heading](docs/b.md#missing)\n";
    testing::write_file(root.path(), "README.md", text);
    testing::write_file(root.path(), "docs/b.md", "# b\n");
    let settings = "[global]\ndisable = [\"MD051\", \"MD057\"]\nexclude = [\"*.md\"]\n";
    testing::write_file(root.path(), ".rumdl.toml", settings);
    testing::write_file(root.path(), ".markdownlintignore", "*.md\n");
    let run = run(root.path(), &[]);
    assert_eq!(run.failures(), ["- Markdown の規約"], "{}", run.stderr);
    for rule in ["MD051", "MD057"] {
        assert!(run.stdout.contains(rule), "{}", run.stdout);
    }
}

#[test]
fn a_folder_inside_a_repository_is_not_a_root() {
    let root = testing::create_repository();
    testing::write_file(root.path(), "docs/a.md", "# a\n");
    let run = run(&root.path().join("docs"), &[]);
    let message = "エラー: リポジトリのルートで実行してください（ここは `docs/` です）\n";
    assert_eq!(run.stderr, message);
    assert_eq!(run.code, Some(2));
}

#[test]
fn a_folder_outside_a_repository_cannot_be_checked() {
    let dir = testing::create_directory();
    let run = run(dir.path(), &[]);
    let message = "エラー: git のリポジトリのルートで実行してください（";
    assert!(run.stderr.starts_with(message), "{}", run.stderr);
    assert_eq!(run.code, Some(2));
}

#[test]
fn every_check_runs_and_the_failures_are_listed_at_the_end() {
    let root = package("pub struct   Meters(pub f64);\n");
    let run = run(root.path(), &[]);
    let summary = "2 個のファイルに、コーディング規約の違反はありません。\n";
    assert!(run.stderr.starts_with(summary), "{}", run.stderr);
    let failures = run.failures();
    assert_eq!(failures.first(), Some(&"- 整形"));
    let skipped = "- テスト: ビルドに失敗したため省略";
    assert_eq!(failures.last(), Some(&skipped));
    assert_eq!(run.code, Some(1));
}

#[test]
fn violations_are_printed_and_exit_with_1() {
    let root = package("pub fn () {}\n");
    let run = run(root.path(), &[]);
    let violation = "src/lib.rs:1:8: syntax-error: 構文エラーがあります（expected identifier）。修正してください。";
    assert_eq!(run.stdout.lines().next(), Some(violation));
    let summary = "2 個のファイルを検査し、1 個のファイルに 1 件の違反が見つかりました。";
    assert!(run.stderr.starts_with(summary), "{}", run.stderr);
    assert_eq!(run.failures().first(), Some(&"- コーディング規約: 1 件"));
    assert_eq!(run.code, Some(1));
}

#[test]
fn arguments_exit_with_2() {
    let root = package("");
    let run = run(root.path(), &["--help"]);
    let message = "エラー: 引数は指定できません。`repo-check` とだけ入力してください\n";
    assert_eq!(run.stderr, message);
    assert_eq!(run.code, Some(2));
}
