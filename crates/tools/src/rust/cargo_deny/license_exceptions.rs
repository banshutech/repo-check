use repository::{Manifest, Repository, license};

pub fn add_to(mut settings: String, repository: &Repository) -> String {
    for manifest in &repository.manifests {
        let written = find_license(repository, manifest);
        if let Some(license) = written.and_then(license::parse)
            && let Some(name) = manifest.package_name()
        {
            let licenses = license
                .requirements()
                .map(|license| license.req.to_string());
            let licenses: Vec<String> = licenses.collect();
            let entry =
                format!("\n[[licenses.exceptions]]\nallow = {licenses:?}\ncrate = \"{name}\"\n");
            settings.push_str(&entry);
        }
    }
    settings
}

fn find_license<'text>(
    repository: &'text Repository,
    manifest: &'text Manifest,
) -> Option<&'text str> {
    let own = manifest.file.text_at("package", "license");
    let root = repository.joined_workspace(manifest);
    own.or_else(|| root?.file.text_at("workspace.package", "license"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    #[test]
    fn a_package_may_have_any_license_of_its_own() {
        let repository = sample_repository::parse(
            r#"
            # file: Cargo.toml
            [package]
            name = "app"
            license = "MIT/Apache-2.0 WITH LLVM-exception"
            "#,
        );
        let entry = "allow = [\"MIT\", \"Apache-2.0 WITH LLVM-exception\"]\ncrate = \"app\"\n";
        let settings = add_to(String::new(), &repository);
        assert!(settings.ends_with(entry), "{settings}");
    }

    #[test]
    fn a_package_may_inherit_its_license() {
        let repository = sample_repository::parse(
            r#"
            # file: Cargo.toml
            [workspace]
            members = ["a"]
            [workspace.package]
            license = "MIT AND Zlib"
            # file: a/Cargo.toml
            [package]
            name = "a"
            license.workspace = true
            "#,
        );
        let entry = "allow = [\"MIT\", \"Zlib\"]\ncrate = \"a\"\n";
        let settings = add_to(String::new(), &repository);
        assert!(settings.ends_with(entry), "{settings}");
    }
}
