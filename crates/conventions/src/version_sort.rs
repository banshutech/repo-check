use std::cmp::Ordering;

pub fn compare(first: &str, second: &str) -> Ordering {
    let (first, second) = (chunks(first), chunks(second));
    let mut pairs = first.iter().zip(&second);
    let different = pairs.find_map(|(first, second)| {
        let order = match (first.parse::<u64>(), second.parse::<u64>()) {
            (Ok(first), Ok(second)) => first.cmp(&second),
            _ => sort_key(first).cmp(&sort_key(second)),
        };
        (order != Ordering::Equal).then_some(order)
    });
    different.unwrap_or_else(|| first.len().cmp(&second.len()))
}

fn sort_key(text: &str) -> String {
    text.replace('_', " ")
}

fn chunks(text: &str) -> Vec<String> {
    let mut chunks: Vec<String> = Vec::new();
    for letter in text.chars() {
        let is_same_kind = |chunk: &&mut String| {
            chunk.ends_with(|last: char| last.is_ascii_digit() == letter.is_ascii_digit())
        };
        match chunks.last_mut().filter(is_same_kind) {
            Some(chunk) => chunk.push(letter),
            None => chunks.push(letter.to_string()),
        }
    }
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_compared_by_value() {
        let mut names = vec!["x16", "x8", "ab", "a_b", "a", "u256", "u8"];
        names.sort_by(|first, second| compare(first, second));
        assert_eq!(names, ["a", "a_b", "ab", "u8", "u256", "x8", "x16"]);
    }
}
