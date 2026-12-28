use crate::definition::check::Check;
use crate::definition::dir_in_repository::DirInRepository;
use crate::definition::scratch_dir;

pub fn check() -> Check {
    let options = "--verbose --redact --no-banner --ignore-gitleaks-allow --max-archive-depth 1";
    let (dir, copy) = (scratch_dir::PATH, scratch_dir::COPY_PARENT);
    let command = format!("gitleaks dir {options} --gitleaks-ignore-path {dir} {copy}");
    Check::new("秘密情報", &DirInRepository::root(), &command)
}
