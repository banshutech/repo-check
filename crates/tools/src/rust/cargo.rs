use crate::definition::check::{BuildRole, Check};
use crate::definition::dir_in_repository::DirInRepository;
use crate::definition::scratch_dir;

pub const EXTRA_CHECK_PACKAGE: &str = "extra-repo-check";

const RUSTDOC_LINTS_THAT_ACCEPT_CLAP_HELP: &str =
    "--deny warnings --allow rustdoc::bare_urls --allow rustdoc::invalid_html_tags";

pub fn build_root_workspace() -> Check {
    let command = "cargo build --workspace --all-targets --all-features --locked";
    Check {
        build_role: BuildRole::IsBuild,
        ..Check::new("ビルド", &DirInRepository::root(), command)
    }
}

pub fn document_root_workspace() -> Check {
    let options = "--workspace --no-deps --all-features --locked";
    let command = format!("cargo doc {options} --target-dir {}", scratch_dir::PATH);
    let check = Check::new("ドキュメント", &DirInRepository::root(), &command);
    check
        .with_variable(
            "RUSTDOCFLAGS",
            RUSTDOC_LINTS_THAT_ACCEPT_CLAP_HELP.to_owned(),
        )
        .needing_build()
}

pub fn test_root_workspace() -> Check {
    let command = "cargo test --workspace --all-features --locked --no-fail-fast";
    let check = Check::new("テスト", &DirInRepository::root(), command);
    check.needing_build()
}

pub fn run_extra_checks() -> Check {
    let command = format!("cargo run --package {EXTRA_CHECK_PACKAGE} --all-features --locked");
    let check = Check::new("リポジトリ固有の検査", &DirInRepository::root(), &command);
    check.needing_build()
}
