use super::python_project::PythonProject;
use super::ruff;
use crate::definition::check::Check;
use crate::definition::generated_file::GeneratedFile;
use crate::definition::scratch_dir;

const SCRIPT_NAME: &str = "conventions.py";

pub fn check(project: &PythonProject) -> Option<Check> {
    if project.files.is_empty() {
        return None;
    }
    let dir = project.dir.path_to(scratch_dir::PATH);
    let files = ruff::file_list_name(project);
    let command = format!("uv run --locked python -X utf8 {dir}/{SCRIPT_NAME} {dir}/{files}");
    let check = Check::new("Python のコーディング規約", &project.dir, &command);
    Some(check.with_argument(project.dir.as_path().display().to_string()))
}

pub fn script() -> GeneratedFile {
    let text = include_str!("../../../../python/conventions.py");
    GeneratedFile::new(SCRIPT_NAME, text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    #[test]
    fn the_script_reads_the_files_of_the_project() {
        let paths = ["a b/m.py", "a b/pyproject.toml", "c/pyproject.toml"];
        let projects = PythonProject::find_all(&sample_repository::with_files(&paths));
        let scratch = "../target/repo-check";
        let expected = [
            format!("{scratch}/conventions.py"),
            format!("{scratch}/ruff-1-a-b/files.txt"),
            "a b".to_owned(),
        ];
        let check_of_files = check(&projects[0]).expect("the project has a file");
        assert!(check_of_files.arguments.ends_with(&expected));
        assert!(check(&projects[1]).is_none());
    }
}
