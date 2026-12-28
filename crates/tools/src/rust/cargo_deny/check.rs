use super::license_exceptions;
use crate::definition::check::Check;
use crate::definition::dir_in_repository::DirInRepository;
use crate::definition::generated_file::GeneratedFile;
use crate::definition::scratch_dir;
use repository::Repository;

const SETTINGS_NAME: &str = "deny.toml";

pub fn list_checks(dir: &DirInRepository) -> [Check; 2] {
    [
        check(
            "脆弱性、ライセンス、取得元",
            dir,
            "advisories licenses sources",
        ),
        check("未使用の workspace.dependencies", dir, "bans"),
    ]
}

fn check(name: &'static str, dir: &DirInRepository, kinds: &str) -> Check {
    let settings = dir.path_to(scratch_dir::PATH);
    let command = format!("cargo deny --locked --config {settings}/{SETTINGS_NAME} check {kinds}");
    Check::new(name, dir, &command)
}

pub fn settings(repository: &Repository) -> GeneratedFile {
    let settings = license_exceptions::add_to(include_str!("deny.toml").to_owned(), repository);
    GeneratedFile::new(SETTINGS_NAME, &settings)
}
