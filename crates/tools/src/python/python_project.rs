use super::python_file;
use crate::definition::dir_in_repository::DirInRepository;
use repository::{Repository, TomlFile};
use std::path::{Path, PathBuf};

pub struct PythonProject {
    pub dir: DirInRepository,
    pub files: Vec<PathBuf>,
    pub nested_dirs: Vec<PathBuf>,
    pub requires_python: Option<String>,
    number: usize,
}

impl PythonProject {
    pub fn find_all(repository: &Repository) -> Vec<Self> {
        let mut projects: Vec<&TomlFile> = repository.python_projects.iter().collect();
        projects.sort_by_key(|project| &project.dir);
        let dirs: Vec<&Path> = projects
            .iter()
            .map(|project| project.dir.as_path())
            .collect();
        let mut found = Vec::new();
        for (index, project) in projects.iter().enumerate() {
            let dir = &project.dir;
            let nested_dirs = find_nested_dirs(dir, &dirs, &repository.submodules);
            let is_own = |path: &&PathBuf| {
                let mut nested = nested_dirs.iter();
                path.starts_with(dir) && !nested.any(|nested| path.starts_with(nested))
            };
            let files = repository.paths.iter();
            let files = files.filter(|path| python_file::is_python(path));
            found.push(Self {
                dir: DirInRepository::new(dir),
                files: files.filter(is_own).cloned().collect(),
                nested_dirs,
                requires_python: project
                    .text_at("project", "requires-python")
                    .map(str::to_owned),
                number: index + 1,
            });
        }
        found
    }

    pub fn path_from_project<'path>(&self, path: &'path Path) -> &'path Path {
        path.strip_prefix(self.dir.as_path()).unwrap_or(path)
    }

    pub fn name_for(&self, tool: &str) -> String {
        let number = self.number;
        if self.dir.is_root() {
            return format!("{tool}-{number}-root");
        }
        let dir = self.dir.as_path().to_string_lossy();
        let name = dir.replace(['/', ' '], "-");
        format!("{tool}-{number}-{name}")
    }
}

fn find_nested_dirs(dir: &Path, projects: &[&Path], submodules: &[PathBuf]) -> Vec<PathBuf> {
    let others = projects.iter().copied().filter(|other| *other != dir);
    let others = others.chain(submodules.iter().map(PathBuf::as_path));
    let nested = others.filter(|other| other.starts_with(dir));
    nested.map(Path::to_path_buf).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    #[test]
    fn a_file_belongs_to_the_nearest_project() {
        let paths = [
            "a/b c/m.py",
            "a/b c/pyproject.toml",
            "a.py",
            "dist/b.pyi",
            "libs/other/c.py",
            "notes.ipynb",
            "pyproject.toml",
        ];
        let mut repository = sample_repository::with_files(&paths);
        repository.submodules = vec![PathBuf::from("libs/other")];
        let projects = PythonProject::find_all(&repository);
        let [outer, inner] = projects.as_slice() else {
            panic!("there are two projects");
        };
        assert_eq!(
            outer.files,
            ["a.py", "dist/b.pyi", "notes.ipynb"].map(PathBuf::from)
        );
        assert_eq!(
            outer.nested_dirs,
            ["a/b c", "libs/other"].map(PathBuf::from)
        );
        assert_eq!(inner.files, [PathBuf::from("a/b c/m.py")]);
        assert!(inner.nested_dirs.is_empty());
    }

    #[test]
    fn projects_with_similar_names_have_their_own_files() {
        let paths = ["a/b/pyproject.toml", "a-b/pyproject.toml"];
        let projects = PythonProject::find_all(&sample_repository::with_files(&paths));
        let names = projects.iter();
        let names = names.map(|project| project.name_for("ruff"));
        let names: Vec<String> = names.collect();
        assert_eq!(names, ["ruff-1-a-b", "ruff-2-a-b"]);
    }
}
