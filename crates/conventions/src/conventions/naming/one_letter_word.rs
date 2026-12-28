use crate::syntax::ParsedFile;
use crate::violation::Violation;
use syn::ext::IdentExt;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for ident in file.declared_non_type_names() {
        let name = ident.unraw().to_string();
        if has_one_letter_word(&name) {
            let message = format!(
                "`{name}` に1文字の単語があります。前後の単語とつなげるか、末尾に移動してください。"
            );
            violations.push(file.violation_at(ident.span(), &message));
        }
    }
    violations
}

fn has_one_letter_word(name: &str) -> bool {
    let name = name.trim_matches('_');
    let name = name.strip_suffix("_mut").unwrap_or(name);
    let Some((others, _)) = name.rsplit_once('_') else {
        return false;
    };
    others.split('_').any(|word| {
        let is_article = word.eq_ignore_ascii_case("a");
        word.len() == 1 && word.chars().all(|c| c.is_ascii_alphabetic()) && !is_article
    })
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn only_the_last_word_may_be_one_letter() {
        let code = r"
            mod b_tree;
            const X_MAX: u8 = 1;
            struct S { min_x: u8, y_min: u8 }
            fn a_test() { let v_ref = 1; let point_2 = 2; }
            impl S { fn x_mut(&mut self) {} fn point_x_mut(&mut self) {} }
            impl S { const Z_MAX: u8 = 1; }
            impl T for S { fn as_c_str(&self) {} }
            fn _x() {}
            fn x_min_mut<const N_MAX: u8>() {}
            use a::b as c_d;
        ";
        assert_eq!(
            sample_report::lines(code, "one-letter-word"),
            [1, 2, 3, 4, 6, 9, 9, 10]
        );
    }
}
