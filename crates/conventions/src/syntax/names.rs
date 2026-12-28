pub fn is_pascal_case(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_uppercase())
        && name.chars().all(|c| c.is_ascii_alphanumeric())
}

pub fn is_type_name(name: &str) -> bool {
    is_pascal_case(name) && name.contains(|c: char| c.is_ascii_lowercase())
}
