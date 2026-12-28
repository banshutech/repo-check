use std::path::{Component, Path, PathBuf};

#[must_use]
pub fn resolve(dir: &Path, path: &str) -> PathBuf {
    let mut resolved = PathBuf::new();
    for component in dir.join(path.replace('\\', "/")).components() {
        let can_go_up = matches!(
            resolved.components().next_back(),
            Some(Component::Normal(_))
        );
        match component {
            Component::CurDir => {}
            Component::ParentDir if can_go_up => {
                resolved.pop();
            }
            Component::ParentDir
            | Component::Normal(_)
            | Component::Prefix(_)
            | Component::RootDir => resolved.push(component),
        }
    }
    resolved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_parent_directories() {
        let resolved = |dir: &str, path: &str| resolve(Path::new(dir), path);
        assert_eq!(resolved("crates/a", "../b"), Path::new("crates/b"));
        assert_eq!(resolved("", "./a/../b//c/"), Path::new("b/c"));
        assert_eq!(resolved("a", "..\\..\\x"), Path::new("../x"));
    }
}
