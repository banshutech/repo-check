const LIMIT: usize = 100;

pub fn fits(line: &str) -> bool {
    line.chars().count() <= LIMIT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn characters_are_counted_and_not_bytes() {
        assert!(fits(&"あ".repeat(100)));
        assert!(!fits(&"あ".repeat(101)));
    }
}
