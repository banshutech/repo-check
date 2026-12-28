use super::convention::Convention;
use super::general;

pub const SYNTAX_ERROR: &str = "syntax-error";

pub const ALL: &[Convention] = &[
    Convention::new(SYNTAX_ERROR),
    Convention::new("code-before-main").for_files(general::code_before_main::check),
];
