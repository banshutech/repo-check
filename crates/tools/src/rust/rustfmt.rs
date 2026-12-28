use crate::definition::check::Check;
use crate::definition::dir_in_repository::DirInRepository;
use crate::definition::generated_file::GeneratedFile;
use crate::definition::required_tool::RequiredTool;
use crate::definition::scratch_dir;

const SETTINGS_NAME: &str = "rustfmt.toml";

pub fn check(dir: &DirInRepository) -> Check {
    let settings = dir.path_to(scratch_dir::PATH);
    let options = "--config hex_literal_case=Lower,format_macro_matchers=true --check";
    let command = format!("cargo fmt -- --config-path {settings}/{SETTINGS_NAME} {options}");
    let rustfmt = RequiredTool::new("rustfmt", "cargo fmt --version");
    Check::new("整形", dir, &command).with_required_tool(rustfmt)
}

pub fn no_settings() -> GeneratedFile {
    GeneratedFile::new(SETTINGS_NAME, "")
}
