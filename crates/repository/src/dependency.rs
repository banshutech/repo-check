use crate::{Manifest, relative_path, toml_values};
use std::path::PathBuf;
use toml::Value;

const KINDS: &[&str] = &["dependencies", "dev-dependencies", "build-dependencies"];

#[derive(Debug)]
pub struct Dependency<'text> {
    pub key: &'text str,
    pub package_name: &'text str,
    value: &'text Value,
}

impl<'text> Dependency<'text> {
    fn is_inherited(&self) -> bool {
        toml_values::is_inherited(self.value)
    }

    pub(crate) fn dir(&self, manifest: &Manifest, root: &Manifest) -> Option<PathBuf> {
        let (file, value) = if self.is_inherited() {
            let shared = root.file.table_at("workspace.dependencies")?;
            (&root.file, shared.get(self.key)?)
        } else {
            (&manifest.file, self.value)
        };
        let path = value.get("path")?.as_str()?;
        Some(relative_path::resolve(&file.dir, path))
    }
}

impl Manifest {
    #[must_use]
    pub fn dependencies(&self) -> Vec<Dependency<'_>> {
        let mut found = Vec::new();
        for &kind in KINDS {
            found.extend(find_in_table(self.file.table.get(kind)));
        }
        for (_, value) in self.file.table_at("target").into_iter().flatten() {
            for &kind in KINDS {
                found.extend(find_in_table(value.get(kind)));
            }
        }
        found
    }
}

fn find_in_table(entries: Option<&Value>) -> Vec<Dependency<'_>> {
    let entries = entries.and_then(Value::as_table).into_iter().flatten();
    let dependencies = entries.map(|(key, value)| Dependency {
        key,
        package_name: value.get("package").and_then(Value::as_str).unwrap_or(key),
        value,
    });
    dependencies.collect()
}

#[cfg(test)]
mod tests {
    use crate::Repository;

    #[test]
    fn finds_dependencies_of_every_kind_by_their_package() {
        let repository = Repository::from_sample(
            r#"
            # file: Cargo.toml
            [dependencies]
            a = "1"
            b = { package = "real", version = "2" }
            [target.'cfg(unix)'.dev-dependencies]
            c = { path = "c" }
            "#,
        );
        let manifest = &repository.manifests[0];
        let dependencies = manifest.dependencies();
        let names = dependencies
            .iter()
            .map(|dependency| dependency.package_name);
        let names: Vec<&str> = names.collect();
        assert_eq!(names, ["a", "real", "c"]);
    }
}
