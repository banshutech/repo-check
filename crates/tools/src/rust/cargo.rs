use crate::definition::check::{BuildRole, Check};
use crate::definition::dir_in_repository::DirInRepository;

pub fn build_root_workspace() -> Check {
    let command = "cargo build --workspace --all-targets --all-features --locked";
    Check {
        build_role: BuildRole::IsBuild,
        ..Check::new("ビルド", &DirInRepository::root(), command)
    }
}

pub fn test_root_workspace() -> Check {
    let command = "cargo test --workspace --all-features --locked --no-fail-fast";
    let check = Check::new("テスト", &DirInRepository::root(), command);
    check.needing_build()
}
