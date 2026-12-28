use std::path::Path;
use std::process::Command;

struct Run {
    code: Option<i32>,
    stderr: String,
}

fn run(root: &Path, args: &[&str]) -> Run {
    let output = Command::new(env!("CARGO_BIN_EXE_repo-check"))
        .args(args)
        .current_dir(root)
        .output()
        .expect("the program is built");
    Run {
        code: output.status.code(),
        stderr: String::from_utf8(output.stderr).expect("the output is UTF-8"),
    }
}

#[test]
fn a_repository_without_problems_exits_with_0() {
    let root = testing::create_repository();
    let run = run(root.path(), &[]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    let message = "すべて成功しました。\n";
    assert!(run.stderr.ends_with(message), "{}", run.stderr);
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
fn arguments_exit_with_2() {
    let root = testing::create_repository();
    let run = run(root.path(), &["--help"]);
    let message = "エラー: 引数は指定できません。`repo-check` とだけ入力してください\n";
    assert_eq!(run.stderr, message);
    assert_eq!(run.code, Some(2));
}
