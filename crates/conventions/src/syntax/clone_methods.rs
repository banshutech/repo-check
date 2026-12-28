const NAMES: &[&str] = &["clone", "to_owned", "to_path_buf", "to_vec"];

pub fn cloned_source(expression: &str) -> Option<&str> {
    let (source, method) = expression.rsplit_once('.')?;
    let method = method.strip_suffix("()")?;
    NAMES.contains(&method).then_some(source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_clone_of_the_whole_value_counts() {
        assert_eq!(cloned_source("self.name.clone()"), Some("self.name"));
        assert_eq!(cloned_source("dir.to_path_buf()"), Some("dir"));
        assert_eq!(cloned_source("self.name.len()"), None);
        assert_eq!(cloned_source("id.to_string()"), None);
    }
}
