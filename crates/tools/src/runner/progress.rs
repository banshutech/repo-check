use crate::definition::check::{Check, Outcome};
use std::env;
use std::io;
use std::time::Duration;

const BOLD_CYAN: &str = "\u{1b}[1;36m";
const RESET: &str = "\u{1b}[0m";

pub fn can_show_color() -> bool {
    use std::io::IsTerminal;

    let is_refused = env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty());
    io::stderr().is_terminal() && !is_refused
}

pub fn describe_start(check: &Check, is_colored: bool) -> String {
    let mut heading = format!("[{}]", check.title());
    if is_colored {
        heading = format!("{BOLD_CYAN}{heading}{RESET}");
    }
    if !check.omitted_arguments.is_empty() {
        heading.push_str(" （オプションの一部は省略）");
    }
    format!("{heading}\n$ {}", check.shown_command())
}

pub fn describe_end(outcome: Outcome, elapsed: Duration) -> String {
    let result = match outcome {
        Outcome::Succeeded => "成功",
        Outcome::Failed => "失敗",
    };
    format!("→ {result}（{:.1} 秒）", elapsed.as_secs_f64())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::dir_in_repository::DirInRepository;

    fn check() -> Check {
        Check::new("lint", &DirInRepository::root(), "cargo clippy --locked")
    }

    #[test]
    fn the_command_has_its_own_line() {
        let expected = "[lint]\n$ cargo clippy --locked";
        assert_eq!(describe_start(&check(), false), expected);
    }

    #[test]
    fn the_heading_says_that_options_are_omitted() {
        let check = check().with_omitted_arguments("-- --deny warnings");
        let expected = "[lint] （オプションの一部は省略）\n$ cargo clippy --locked";
        assert_eq!(describe_start(&check, false), expected);
    }

    #[test]
    fn only_the_name_is_colored() {
        let expected = "\u{1b}[1;36m[lint]\u{1b}[0m\n$ cargo clippy --locked";
        assert_eq!(describe_start(&check(), true), expected);
    }

    #[test]
    fn the_end_says_the_result_and_the_time() {
        let elapsed = Duration::from_millis(2_640);
        let describe = |outcome| describe_end(outcome, elapsed);
        assert_eq!(describe(Outcome::Succeeded), "→ 成功（2.6 秒）");
        assert_eq!(describe(Outcome::Failed), "→ 失敗（2.6 秒）");
    }
}
