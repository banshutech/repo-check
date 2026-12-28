pub fn field_and_value(body: &str) -> Option<(&str, &str)> {
    let (field, value) = body.strip_prefix("self.")?.split_once('=')?;
    let inside_some = value
        .strip_prefix("Some(")
        .and_then(|rest| rest.strip_suffix(')'));
    Some((field, inside_some.unwrap_or(value)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_value_may_be_inside_some() {
        assert_eq!(field_and_value("self.a=b"), Some(("a", "b")));
        assert_eq!(field_and_value("self.a=Some(b)"), Some(("a", "b")));
        assert_eq!(field_and_value("a=b"), None);
    }
}
