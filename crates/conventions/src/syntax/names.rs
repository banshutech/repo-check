pub fn is_snake_case(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

pub fn is_pascal_case(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_uppercase())
        && name.chars().all(|c| c.is_ascii_alphanumeric())
}

pub fn is_type_name(name: &str) -> bool {
    is_pascal_case(name) && name.contains(|c: char| c.is_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_name_cases() {
        assert!(is_snake_case("file_2"));
        assert!(!is_snake_case("File"));
        assert!(!is_snake_case("_x"));
        assert!(is_pascal_case("Builder2"));
        assert!(!is_pascal_case("my_derive"));
        assert!(!is_pascal_case("My_derive"));
        assert!(is_type_name("Builder") && !is_type_name("MAX"));
    }
}
