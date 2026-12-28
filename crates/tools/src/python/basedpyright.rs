use super::python_project::PythonProject;
use super::{python_file, uv};
use crate::definition::check::Check;
use crate::definition::generated_file::GeneratedFile;
use crate::definition::scratch_dir;
use std::path::{Path, PathBuf};

pub fn check(project: &PythonProject) -> Option<Check> {
    if list_typed_files(project).is_empty() {
        return None;
    }
    let dir = project.dir.path_to(scratch_dir::PATH);
    let command = format!("basedpyright --project {dir}/{}", settings_name(project));
    Some(uv::build_check(project, "Python の型", &command))
}

pub fn shared_settings() -> GeneratedFile {
    GeneratedFile::new("basedpyright.json", include_str!("basedpyright.json"))
}

pub fn project_settings(project: &PythonProject) -> GeneratedFile {
    let dir = format!("../../{}", project.dir.as_path().display());
    let dir = dir.trim_end_matches('/');
    let files = list_typed_files(project).into_iter();
    let files = files.map(|path| format!("\"../../{}\"", path.display()));
    let include = files.collect::<Vec<String>>().join(", ");
    let typings = project.dir.as_path().join("typings");
    let has_stubs = project.files.iter().any(|path| path.starts_with(&typings));
    let stubs = if has_stubs {
        format!(",\n  \"stubPath\": \"{dir}/typings\"")
    } else {
        String::new()
    };
    let text = format!(
        r#"{{
  "extends": "./basedpyright.json",
  "include": [{include}],
  "exclude": [],
  "executionEnvironments": [{{ "root": "{dir}", "extraPaths": ["{dir}/src"] }}]{stubs}
}}
"#
    );
    GeneratedFile::new(&settings_name(project), &text)
}

fn list_typed_files(project: &PythonProject) -> Vec<&Path> {
    let files = project.files.iter().map(PathBuf::as_path);
    files
        .filter(|path| !python_file::is_notebook(path))
        .collect()
}

fn settings_name(project: &PythonProject) -> String {
    format!("{}.json", project.name_for("basedpyright"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    fn settings_of(paths: &[&str]) -> String {
        let projects = PythonProject::find_all(&sample_repository::with_files(paths));
        project_settings(&projects[0]).text
    }

    #[test]
    fn files_are_listed_from_the_settings() {
        let settings = settings_of(&["a/b c/m.py", "a/b c/pyproject.toml"]);
        assert!(settings.contains("\"include\": [\"../../a/b c/m.py\"]"));
        let settings = settings_of(&["pyproject.toml", "a.py", "dist/b.pyi", "notes.ipynb"]);
        assert!(settings.contains("[\"../../a.py\", \"../../dist/b.pyi\"]"));
    }

    #[test]
    fn stubs_are_used_when_there_are_any() {
        let has_stubs = |path: &str| settings_of(&["pyproject.toml", path]).contains("stubPath");
        assert!(has_stubs("typings/a.pyi") && !has_stubs("a.py"));
    }

    #[test]
    fn notebooks_have_no_types_to_check() {
        let paths = ["pyproject.toml", "a.ipynb"];
        let projects = PythonProject::find_all(&sample_repository::with_files(&paths));
        assert!(check(&projects[0]).is_none());
    }

    #[test]
    fn imports_start_at_the_project() {
        let settings = settings_of(&["a/m.py", "a/pyproject.toml"]);
        let root = "[{ \"root\": \"../../a\", \"extraPaths\": [\"../../a/src\"] }]";
        assert!(settings.contains(root), "{settings}");
    }
}
