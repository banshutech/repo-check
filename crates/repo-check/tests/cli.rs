use std::process::Command;

struct Run {
    code: Option<i32>,
    stderr: String,
}

fn run(args: &[&str]) -> Run {
    let output = Command::new(env!("CARGO_BIN_EXE_repo-check"))
        .args(args)
        .output()
        .expect("the program is built");
    Run {
        code: output.status.code(),
        stderr: String::from_utf8(output.stderr).expect("the output is UTF-8"),
    }
}

#[test]
fn success_exits_with_0() {
    let run = run(&[]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    let message = "すべて成功しました。\n";
    assert!(run.stderr.ends_with(message), "{}", run.stderr);
}

#[test]
fn arguments_exit_with_2() {
    let run = run(&["--help"]);
    let message = "エラー: 引数は指定できません。`repo-check` とだけ入力してください\n";
    assert_eq!(run.stderr, message);
    assert_eq!(run.code, Some(2));
}
