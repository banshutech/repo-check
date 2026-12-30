use super::const_lines::ConstLines;
use super::lint_scope::LintScope;
use crate::definition::check::{Check, Outcome, SuccessCondition};
use crate::definition::scratch_dir;
use repository::LineNumber;
use std::fs;
use std::path::Path;
use std::process::Output;

const LINTS: &str = "-- --cap-lints warn \
                     --warn clippy::cast_possible_truncation \
                     --warn clippy::cast_possible_wrap --warn clippy::cast_sign_loss";

pub fn check(scope: &LintScope<'_>) -> Check {
    let code = scope.select_all_code();
    let command = format!("cargo clippy {code} --all-features --locked");
    let target_dir = scope.dir.path_to(scratch_dir::PATH);
    let output = format!("--target-dir {target_dir}/casts --message-format short --color never");
    let check = Check::new("整数の型変換", &scope.dir, &format!("{command} {output}"));
    let check = check.with_variable("CARGO_BUILD_WARNINGS", "warn".to_owned());
    Check {
        success_condition: SuccessCondition::Judge(judge),
        ..check.with_omitted_arguments(LINTS)
    }
}

fn judge(output: &Output, dir: &Path) -> Outcome {
    let text = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        eprintln!("{text}");
        return Outcome::Failed;
    }
    let lossy = text
        .lines()
        .filter(|line| is_between_integers(line) && !is_in_const(line, dir));
    let lossy: Vec<&str> = lossy.collect();
    if lossy.is_empty() {
        return Outcome::Succeeded;
    }
    eprintln!("{}", lossy.join("\n"));
    eprintln!("`as` による変換で値が変わる可能性があります。`try_from` を使用してください。");
    Outcome::Failed
}

fn is_in_const(message: &str, dir: &Path) -> bool {
    let place = message.split(": warning").next().unwrap_or_default();
    let mut parts = place.rsplitn(3, ':').skip(1);
    let line = parts.next().and_then(|line| line.parse::<usize>().ok());
    let text = parts
        .next()
        .and_then(|path| fs::read_to_string(dir.join(path)).ok());
    let (Some(line), Some(text)) = (line, text) else {
        return false;
    };
    ConstLines::of(&text).contains(LineNumber::new(line))
}

fn is_between_integers(line: &str) -> bool {
    let Some((_, cast)) = line.split_once("casting `") else {
        return false;
    };
    let mut types = cast.split('`').step_by(2).take(2);
    types.all(|name| name.starts_with(['i', 'u']))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_casts_between_integers_are_reported() {
        assert!(is_between_integers(
            "a.rs:2:6: warning: casting `u64` to `u8` may truncate"
        ));
        assert!(is_between_integers(
            "a.rs:2:6: warning: casting `u32` to `i32` may wrap around the value"
        ));
        assert!(!is_between_integers(
            "a.rs:2:6: warning: casting `f64` to `u8` may truncate"
        ));
        assert!(!is_between_integers(
            "a.rs:2:6: warning: casting `f64` to `f32` may truncate"
        ));
        assert!(!is_between_integers("warning: unused variable: `u8`"));
    }

    #[test]
    fn casts_in_const_code_are_known_by_their_place() {
        let root = testing::create_directory();
        testing::write_file(root.path(), "src/a.rs", "const A: u8 = 1;\nfn f() {}\n");
        let is_in_const = |line: &str| is_in_const(line, root.path());
        assert!(is_in_const(
            "src/a.rs:1:5: warning: casting `u64` to `u8` may truncate"
        ));
        assert!(!is_in_const(
            "src/a.rs:2:5: warning: casting `u64` to `u8` may truncate"
        ));
        assert!(!is_in_const(
            "src/b.rs:1:5: warning: casting `u64` to `u8` may truncate"
        ));
    }
}
