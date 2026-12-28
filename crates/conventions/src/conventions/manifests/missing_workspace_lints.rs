use crate::violation::Violation;
use repository::{Repository, Workspace, toml_values};
use toml::Table;

pub fn check(repository: &Repository) -> Vec<Violation> {
    let mut violations = Vec::new();
    for Workspace { root, packages } in repository.workspaces() {
        let lints = root.file.table_at("workspace.lints");
        if lints.is_none_or(Table::is_empty) {
            continue;
        }
        for member in packages {
            if !member
                .file
                .table
                .get("lints")
                .is_some_and(toml_values::is_inherited)
            {
                let line = member.file.line_of(&["lints"]);
                let message = if member.file.table.contains_key("lints") {
                    "ワークスペースの lint を継承していません。`[lints]` の中身を `workspace = true` だけにしてください。"
                } else {
                    "ワークスペースの lint を継承していません。`[lints]` に `workspace = true` を追加してください。"
                };
                violations.push(Violation::on_line(&member.file.path, line, message));
            }
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn only_members_of_a_workspace_with_lints_are_checked() {
        let files = r#"
            # file: a/Cargo.toml
            [workspace]
            members = ["b", "c"]
            [workspace.lints.rust]
            unsafe_code = "forbid"
            # file: a/b/Cargo.toml
            [package]
            name = "b"
            [lints]
            workspace = true
            # file: a/c/Cargo.toml
            [package]
            name = "c"
            # file: d/Cargo.toml
            [package]
            name = "d"
            [workspace.lints]
        "#;
        let found = sample_report::places(files, "missing-workspace-lints");
        assert_eq!(found, ["a/c/Cargo.toml:1"]);
        let own = files.replace("name = \"c\"", "name = \"c\"\n            [lints.rust]");
        let message = &sample_report::messages(&own, "missing-workspace-lints")[0];
        assert!(message.contains("だけに"), "{message}");
    }
}
