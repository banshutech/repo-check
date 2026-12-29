use super::typescript_project::TypeScriptProject;
use crate::definition::check::Check;
use crate::definition::required_tool::RequiredTool;
use std::path::Path;

pub fn build_check(project: &TypeScriptProject, name: &'static str, command: &str) -> Check {
    let program = command.split(' ').next().unwrap_or_default();
    let manifest = project.dir.as_path().join(Path::new("package.json"));
    let manifest = manifest.to_string_lossy().replace('\\', "/");
    let check = Check::new(
        name,
        &project.dir,
        &format!("bun x --bun --no-install {command}"),
    );
    check.with_required_tool(RequiredTool::new(
        &format!("{program}（{manifest} の依存）"),
        &format!("bun x --bun --no-install {program} --version"),
    ))
}
