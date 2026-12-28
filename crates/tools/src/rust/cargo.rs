use crate::definition::check::Check;
use crate::definition::dir_in_repository::DirInRepository;

pub fn build_root_workspace() -> Check {
    let command = "cargo build --workspace --all-targets --all-features --locked";
    Check::new("ビルド", &DirInRepository::root(), command)
}
