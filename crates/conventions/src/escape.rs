use crate::syntax::tokens;
use proc_macro2::Literal;

pub fn advise(character: char, literal: Option<&Literal>) -> String {
    let Some(literal) = literal else {
        return "削除してください。".to_owned();
    };
    let code = u32::from(character);
    let escape = if character == '\t' {
        "\\t".to_owned()
    } else if character.is_ascii() {
        format!("\\x{code:02X}")
    } else {
        format!("\\u{{{code:X}}}")
    };
    if tokens::is_raw(literal) {
        format!("削除するか、通常の文字列に変えて `{escape}` と書いてください。")
    } else {
        format!("削除するか、`{escape}` と書いてください。")
    }
}
