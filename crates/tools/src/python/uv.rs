use super::python_project::PythonProject;
use crate::definition::check::Check;

pub fn build_check(project: &PythonProject, name: &'static str, command: &str) -> Check {
    Check::new(name, &project.dir, &format!("uv run --locked {command}"))
}
