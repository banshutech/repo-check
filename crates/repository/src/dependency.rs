use crate::{LineNumber, Manifest, relative_path, toml_values};
use std::path::PathBuf;
use toml::Value;

const KINDS: &[&str] = &["dependencies", "dev-dependencies", "build-dependencies"];

#[derive(Debug)]
pub struct Dependency<'text> {
    pub key: &'text str,
    pub package_name: &'text str,
    value: &'text Value,
    table: Vec<&'text str>,
}

impl<'text> Dependency<'text> {
    pub fn is_inherited(&self) -> bool {
        toml_values::is_inherited(self.value)
    }

    pub(crate) fn is_optional(&self) -> bool {
        self.value.get("optional").and_then(Value::as_bool) == Some(true)
    }

    pub fn version(&self) -> Option<&'text str> {
        let version = self.value.get("version").unwrap_or(self.value);
        version.as_str()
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

    pub fn line(&self, manifest: &Manifest) -> LineNumber {
        let keys = [self.table.as_slice(), &[self.key]].concat();
        manifest.file.line_of(&keys)
    }
}

impl Manifest {
    #[must_use]
    pub fn dependencies(&self) -> Vec<Dependency<'_>> {
        let mut found = Vec::new();
        for &kind in KINDS {
            found.extend(find_in_table(&[kind], self.file.table.get(kind)));
        }
        for (target, value) in self.file.table_at("target").into_iter().flatten() {
            for &kind in KINDS {
                found.extend(find_in_table(&["target", target, kind], value.get(kind)));
            }
        }
        found
    }

    #[must_use]
    pub fn workspace_dependencies(&self) -> Vec<Dependency<'_>> {
        let shared = self
            .workspace_table()
            .and_then(|table| table.get("dependencies"));
        find_in_table(&["workspace", "dependencies"], shared)
    }
}

fn find_in_table<'text>(
    table: &[&'text str],
    entries: Option<&'text Value>,
) -> Vec<Dependency<'text>> {
    let entries = entries.and_then(Value::as_table).into_iter().flatten();
    let dependencies = entries.map(|(key, value)| Dependency {
        key,
        package_name: value.get("package").and_then(Value::as_str).unwrap_or(key),
        value,
        table: table.to_vec(),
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
            [workspace.dependencies]
            d = "4"
            "#,
        );
        let manifest = &repository.manifests[0];
        let dependencies = manifest.dependencies();
        let found: Vec<(&str, Option<&str>, usize)> = dependencies
            .iter()
            .map(|dependency| {
                (
                    dependency.package_name,
                    dependency.version(),
                    dependency.line(manifest).get(),
                )
            })
            .collect();
        assert_eq!(
            found,
            [("a", Some("1"), 2), ("real", Some("2"), 3), ("c", None, 5)]
        );
        assert_eq!(manifest.workspace_dependencies().len(), 1);
    }
}
