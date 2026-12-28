use super::lints;
use crate::definition::check::Check;
use crate::definition::dir_in_repository::DirInRepository;
use crate::definition::generated_file::GeneratedFile;
use crate::definition::scratch_dir;

pub fn check(dir: &DirInRepository) -> Check {
    let settings_dir = dir.path_to(scratch_dir::PATH);
    let check = all_code_check(dir).with_variable("CLIPPY_CONF_DIR", settings_dir);
    check.needing_build()
}

pub fn settings() -> GeneratedFile {
    GeneratedFile::new("clippy.toml", include_str!("clippy.toml"))
}

fn all_code_check(dir: &DirInRepository) -> Check {
    let command = "cargo clippy --workspace --all-targets --all-features --locked";
    let command = format!("{command} --target-dir {}", dir.path_to("target"));
    deny(lints::ALL_CODE, Check::new("lint", dir, &command))
}

fn deny(lints: &[&str], check: Check) -> Check {
    let mut check = check.with_lint_arguments("-- --deny warnings");
    for lint in lints {
        check = check.with_lint_arguments(&format!("--deny {lint}"));
    }
    check
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_lint_is_denied() {
        let arguments = all_code_check(&DirInRepository::root()).lint_arguments;
        let is_denied = |lint: &&str| arguments.windows(2).any(|pair| pair == ["--deny", lint]);
        assert!(lints::ALL_CODE.iter().all(is_denied), "{arguments:?}");
    }
}
