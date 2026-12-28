use crate::{Manifest, toml_values};

impl Manifest {
    #[must_use]
    pub fn features(&self) -> Vec<&str> {
        let mut names = Vec::new();
        let mut enabled = Vec::new();
        for (name, value) in self.file.table_at("features").into_iter().flatten() {
            names.push(name.as_str());
            enabled.extend(toml_values::strings_in(Some(value)));
        }
        for dependency in self.dependencies() {
            let explicit = format!("dep:{}", dependency.key);
            if dependency.is_optional() && !enabled.contains(&explicit.as_str()) {
                names.push(dependency.key);
            }
        }
        names
    }
}

#[cfg(test)]
mod tests {
    use crate::Repository;

    #[test]
    fn an_optional_dependency_is_a_feature_unless_it_has_one() {
        let repository = Repository::from_sample(
            r#"
            # file: Cargo.toml
            [features]
            full = ["dep:b"]
            [dependencies]
            a = { version = "1", optional = true }
            b = { version = "1", optional = true }
            c = "1"
            "#,
        );
        assert_eq!(repository.manifests[0].features(), ["full", "a"]);
    }
}
