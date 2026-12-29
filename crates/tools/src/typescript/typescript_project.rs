use super::{package_json, typescript_file};
use crate::definition::dir_in_repository::DirInRepository;
use repository::Repository;
use std::path::{Path, PathBuf};

pub struct TypeScriptProject {
    pub dir: DirInRepository,
    pub files: Vec<PathBuf>,
    pub config_dirs: Vec<PathBuf>,
    pub nested_dirs: Vec<PathBuf>,
    pub has_test_script: bool,
}

impl TypeScriptProject {
    pub fn find_all(repository: &Repository) -> Vec<Self> {
        let mut dirs = find_dirs_with("bun.lock", &repository.paths);
        dirs.sort();
        let mut found = Vec::new();
        for dir in &dirs {
            let others = dirs.iter().filter(|other| *other != dir);
            let others = others.chain(&repository.submodules);
            let nested_dirs = others.filter(|other| other.starts_with(dir));
            let nested_dirs: Vec<PathBuf> = nested_dirs.cloned().collect();
            let is_own = |path: &&PathBuf| {
                let mut nested = nested_dirs.iter();
                path.starts_with(dir) && !nested.any(|nested| path.starts_with(nested))
            };
            let paths = repository.paths.iter().filter(is_own);
            let paths: Vec<PathBuf> = paths.cloned().collect();
            let files = paths.iter();
            let files = files.filter(|path| typescript_file::is_typescript(path));
            let mut package_jsons = repository.package_jsons.iter();
            let package_json = package_jsons.find(|file| file.path == dir.join("package.json"));
            found.push(Self {
                dir: DirInRepository::new(dir),
                files: files.cloned().collect(),
                config_dirs: find_dirs_with("tsconfig.json", &paths),
                nested_dirs,
                has_test_script: package_json
                    .is_some_and(|file| package_json::has_test_script(&file.text)),
            });
        }
        found
    }

    pub fn path_from_project(&self, path: &Path) -> String {
        let path = path.strip_prefix(self.dir.as_path()).unwrap_or(path);
        path.to_string_lossy().replace('\\', "/")
    }
}

fn find_dirs_with(name: &str, paths: &[PathBuf]) -> Vec<PathBuf> {
    let files = paths.iter();
    let files = files.filter(|path| path.file_name().is_some_and(|file| file == name));
    let dirs = files.filter_map(|path| path.parent());
    dirs.map(Path::to_path_buf).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    #[test]
    fn a_file_belongs_to_the_nearest_project() {
        let paths = [
            "a.ts",
            "bun.lock",
            "libs/other/c.ts",
            "notes.js",
            "site/b.tsx",
            "site/tsconfig.json",
            "tools/bun.lock",
            "tools/d.ts",
            "tsconfig.json",
        ];
        let mut repository = sample_repository::with_files(&paths);
        repository.submodules = vec![PathBuf::from("libs/other")];
        let projects = TypeScriptProject::find_all(&repository);
        let [outer, inner] = projects.as_slice() else {
            panic!("there are two projects");
        };
        assert_eq!(outer.files, ["a.ts", "site/b.tsx"].map(PathBuf::from));
        assert_eq!(outer.config_dirs, ["site", ""].map(PathBuf::from));
        assert_eq!(
            outer.nested_dirs,
            ["tools", "libs/other"].map(PathBuf::from)
        );
        assert_eq!(inner.files, [PathBuf::from("tools/d.ts")]);
        assert_eq!(inner.path_from_project(&inner.files[0]), "d.ts");
    }
}
