use crate::syntax::tokens;
use proc_macro2::Literal;

pub fn advise(character: char, literal: Option<&Literal>) -> String {
    let Some(literal) = literal else {
        return "削除してください。".to_owned();
    };
    let escape = if character == '\t' {
        "\\t".to_owned()
    } else {
        format!("\\x{:02X}", u32::from(character))
    };
    if tokens::is_raw(literal) {
        format!("削除するか、通常の文字列に変えて `{escape}` と書いてください。")
    } else {
        format!("削除するか、`{escape}` と書いてください。")
    }
}
