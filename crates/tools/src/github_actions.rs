use crate::definition::check::Check;
use crate::definition::dir_in_repository::DirInRepository;
use crate::definition::generated_file::GeneratedFile;
use crate::definition::required_tool::RequiredTool;
use crate::definition::scratch_dir;
use repository::Repository;
use std::path::Path;

const SETTINGS_NAME: &str = "actionlint.yaml";

const UNKNOWN_RUNNER: &str = "label .+ is unknown";

pub fn check(repository: &Repository) -> Option<Check> {
    if !repository.paths.iter().any(|path| is_workflow(path)) {
        return None;
    }
    let settings = format!("{}/{SETTINGS_NAME}", scratch_dir::PATH);
    let command = format!("actionlint -config-file {settings} -pyflakes= -ignore");
    let name = "GitHub Actions のワークフロー";
    let check = Check::new(name, &DirInRepository::root(), &command);
    let check = check.with_argument(UNKNOWN_RUNNER.to_owned());
    let shellcheck = RequiredTool::new("shellcheck", "shellcheck --version");
    Some(check.with_required_tool(shellcheck))
}

pub fn is_workflow(path: &Path) -> bool {
    let extension = path.extension();
    let is_yaml = extension.is_some_and(|extension| extension == "yml" || extension == "yaml");
    path.starts_with(".github/workflows") && is_yaml
}

pub fn no_settings() -> GeneratedFile {
    GeneratedFile::new(SETTINGS_NAME, "{}\n")
}
