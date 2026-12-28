use super::python_project::PythonProject;
use super::uv;
use crate::definition::check::Check;
use crate::definition::generated_file::GeneratedFile;
use crate::definition::scratch_dir;

pub fn list_checks(project: &PythonProject) -> Vec<Check> {
    if project.files.is_empty() {
        return Vec::new();
    }
    let dir = project.dir.path_to(scratch_dir::PATH);
    let (settings, files) = (settings_name(project), file_list_name(project));
    let options = format!("--config {dir}/{settings} @{dir}/{files}");
    let format = format!("ruff format --check {options}");
    let lint = format!("ruff check --ignore-noqa {options}");
    vec![
        uv::build_check(project, "Python の整形", &format),
        uv::build_check(project, "Python の lint", &lint),
    ]
}

pub fn settings(project: &PythonProject) -> GeneratedFile {
    let version = project.requires_python.as_ref();
    let version = version.map(|version| format!("[project]\nrequires-python = {version:?}\n"));
    GeneratedFile::new(&settings_name(project), &version.unwrap_or_default())
}

pub fn file_list(project: &PythonProject) -> GeneratedFile {
    let paths = project.files.iter();
    let paths = paths.map(|path| project.path_from_project(path).display());
    let lines: Vec<String> = paths.map(|path| format!("{path}\n")).collect();
    GeneratedFile::new(&file_list_name(project), &lines.concat())
}

fn settings_name(project: &PythonProject) -> String {
    format!("{}/pyproject.toml", project.name_for("ruff"))
}

fn file_list_name(project: &PythonProject) -> String {
    format!("{}/files.txt", project.name_for("ruff"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    #[test]
    fn files_are_listed_from_the_project() {
        let paths = ["a/b c/m.py", "a/b c/pyproject.toml"];
        let projects = PythonProject::find_all(&sample_repository::with_files(&paths));
        let project = &projects[0];
        assert_eq!(file_list(project).text, "m.py\n");
        let lint = &list_checks(project)[1].arguments;
        for argument in ["pyproject.toml", "files.txt"] {
            let path = format!("../../target/repo-check/ruff-1-a-b-c/{argument}");
            assert!(lint.iter().any(|written| written.ends_with(&path)));
        }
    }

    #[test]
    fn code_is_checked_for_the_python_version_of_the_project() {
        let settings_of = |files: &str| {
            let projects = PythonProject::find_all(&sample_repository::parse(files));
            settings(&projects[0]).text
        };
        let version = "[project]\nrequires-python = \">=3.10\"\n";
        let files = format!("# file: pyproject.toml\n{version}name = \"a\"\n");
        assert_eq!(settings_of(&files), version);
        assert_eq!(settings_of("# file: pyproject.toml\n"), "");
    }

    #[test]
    fn a_project_without_files_has_nothing_to_check() {
        let paths = ["pyproject.toml", "api/pyproject.toml", "api/a.py"];
        let projects = PythonProject::find_all(&sample_repository::with_files(&paths));
        let counts = projects.iter().map(|project| list_checks(project).len());
        assert_eq!(counts.collect::<Vec<usize>>(), [0, 2]);
    }
}
