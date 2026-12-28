use spdx::Expression;

#[must_use]
pub fn parse(text: &str) -> Option<Expression> {
    Expression::parse(&text.replace('/', " OR ")).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slash_in_a_license_means_or() {
        assert!(parse("MIT/Apache-2.0").is_some() && parse("My License").is_none());
    }
}
