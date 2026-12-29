use serde_json::Value;

pub fn has_test_script(text: &str) -> bool {
    match serde_json::from_str::<Value>(text) {
        Ok(json) => json.pointer("/scripts/test").is_some(),
        Err(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_is_known_by_its_name() {
        assert!(has_test_script(r#"{"scripts": {"test": "bun test"}}"#));
        assert!(!has_test_script(r#"{"scripts": {"e2e": "bun test"}}"#));
        assert!(!has_test_script(r#"{"test": "bun test"}"#));
    }

    #[test]
    fn a_broken_file_is_left_to_bun() {
        assert!(has_test_script("{"));
    }
}
