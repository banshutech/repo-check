use super::bun;
use super::typescript_project::TypeScriptProject;
use crate::definition::check::Check;

const STRICT_OPTIONS: &str = concat!(
    "--strict --strictNullChecks --noImplicitAny --noImplicitThis --strictBindCallApply ",
    "--strictFunctionTypes --strictPropertyInitialization --useUnknownInCatchVariables ",
    "--noFallthroughCasesInSwitch --noImplicitReturns --noUnusedLocals --noUnusedParameters",
);

pub fn list_checks(project: &TypeScriptProject) -> Vec<Check> {
    if project.files.is_empty() {
        return Vec::new();
    }
    let checks = project.config_dirs.iter().map(|dir| {
        let config = project.path_from_project(&dir.join("tsconfig.json"));
        bun::build_check(project, "TypeScript の型", "tsc --noEmit --project")
            .with_argument(config)
            .with_omitted_arguments(STRICT_OPTIONS)
    });
    checks.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_repository;

    #[test]
    fn every_config_is_checked() {
        let paths = [
            "a/b c/m.ts",
            "a/b c/tsconfig.json",
            "a/bun.lock",
            "a/tsconfig.e2e.json",
            "a/tsconfig.json",
        ];
        let projects = TypeScriptProject::find_all(&sample_repository::with_files(&paths));
        let checks = list_checks(&projects[0]);
        let configs = checks.iter().filter_map(|check| check.arguments.last());
        let configs: Vec<&str> = configs.map(String::as_str).collect();
        assert_eq!(configs, ["b c/tsconfig.json", "tsconfig.json"]);
        assert!(checks[0].omitted_arguments.contains(&"--strict".to_owned()));
    }
}
