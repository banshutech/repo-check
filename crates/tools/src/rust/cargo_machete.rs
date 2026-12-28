use crate::definition::check::Check;
use crate::definition::dir_in_repository::DirInRepository;
use crate::definition::required_tool::RequiredTool;
use crate::definition::scratch_dir;

pub fn check() -> Check {
    let command = format!("cargo machete --no-ignore {}", scratch_dir::COPY_PARENT);
    let machete = RequiredTool::new("cargo-machete", "cargo machete --version");
    let check = Check::new("未使用の依存", &DirInRepository::root(), &command);
    check.with_required_tool(machete)
}
