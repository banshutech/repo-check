use super::python_project::PythonProject;
use crate::definition::check::Check;
use crate::definition::required_tool::RequiredTool;

pub fn build_check(project: &PythonProject, name: &'static str, command: &str) -> Check {
    let program = command.split(' ').next().unwrap_or_default();
    let manifest = project.dir.as_path().join("pyproject.toml");
    let manifest = manifest.to_string_lossy().replace('\\', "/");
    let check = Check::new(name, &project.dir, &format!("uv run --locked {command}"));
    check.with_required_tool(RequiredTool::new(
        &format!("{program}（{manifest} の依存）"),
        &format!("uv run --locked {program} --version"),
    ))
}
