use std::fmt::{self, Display, Formatter};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct LineNumber(usize);

impl LineNumber {
    pub const FIRST: Self = Self(1);

    #[must_use]
    pub fn new(number: usize) -> Self {
        Self(number.max(1))
    }

    #[must_use]
    pub fn from_index(index: usize) -> Self {
        Self(index + 1)
    }

    #[must_use]
    pub fn at_offset(text: &str, offset: usize) -> Self {
        let before = text.get(..offset).unwrap_or_default();
        Self::from_index(before.matches('\n').count())
    }

    #[must_use]
    pub fn get(self) -> usize {
        self.0
    }
}

impl Display for LineNumber {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_start_at_one() {
        assert_eq!(LineNumber::from_index(0), LineNumber::FIRST);
        assert_eq!(LineNumber::new(0), LineNumber::FIRST);
        let third = LineNumber::new(3);
        assert_eq!(third.get(), 3);
        assert_eq!(third.to_string(), "3");
    }

    #[test]
    fn an_offset_belongs_to_the_line_around_it() {
        assert_eq!(LineNumber::at_offset("a\nb\n", 1), LineNumber::FIRST);
        assert_eq!(LineNumber::at_offset("a\nb\n", 2), LineNumber::new(2));
    }
}
