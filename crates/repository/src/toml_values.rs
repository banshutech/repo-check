use toml::Value;

pub fn is_inherited(value: &Value) -> bool {
    value.get("workspace").and_then(Value::as_bool) == Some(true)
}

pub fn strings_in(value: Option<&Value>) -> Vec<&str> {
    let items = value.and_then(Value::as_array).into_iter().flatten();
    items.filter_map(Value::as_str).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use toml::Table;

    #[test]
    fn only_an_explicit_true_inherits() {
        let value = |text: &str| {
            let table: Table = text.parse().expect("the text is TOML");
            table["a"].clone()
        };
        assert!(is_inherited(&value("a.workspace = true")));
        assert!(!is_inherited(&value("a.workspace = false")) && !is_inherited(&value("a = true")));
        assert_eq!(strings_in(Some(&value("a = [\"b\", 1]"))), ["b"]);
    }
}
