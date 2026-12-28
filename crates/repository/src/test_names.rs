use std::path::Path;

const TEST_WORDS: &[&str] = &[
    "bench",
    "benches",
    "benchmark",
    "benchmarks",
    "fuzz",
    "test",
    "testing",
    "tests",
];

#[must_use]
pub fn is_test_dir(path: &Path) -> bool {
    path.iter()
        .any(|name| has_test_word(&name.to_string_lossy()))
}

#[must_use]
pub fn is_test_feature(name: &str) -> bool {
    has_test_word(name)
}

fn has_test_word(name: &str) -> bool {
    let mut words = name.split(['-', '_']);
    words.any(|word| TEST_WORDS.contains(&word))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_for_tests_has_one_of_the_names() {
        let is_test = |path: &str| is_test_dir(Path::new(path));
        assert!(is_test("testing/a") && is_test("crates/fuzz") && is_test("test-helper"));
        assert!(!is_test("crates/contest") && !is_test("fuzz.v2") && !is_test(""));
    }

    #[test]
    fn a_feature_for_tests_has_the_word_test() {
        assert!(is_test_feature("slow-test") && is_test_feature("testing"));
        assert!(!is_test_feature("fastest") && !is_test_feature("contest"));
    }
}
