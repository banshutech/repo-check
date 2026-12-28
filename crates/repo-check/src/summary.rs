use conventions::{Report, ReportEntry};
use repository::Repository;
use std::collections::BTreeSet;
use std::path::Path;

pub fn describe(report: &Report, repository: &Repository) -> String {
    let checked = repository.count_checked_files();
    let files: BTreeSet<&Path> = report.entries.iter().map(ReportEntry::path).collect();
    if files.is_empty() {
        format!("{checked} 個のファイルに、コーディング規約の違反はありません。")
    } else {
        let files = files.len();
        let count = report.entries.len();
        format!(
            "{checked} 個のファイルを検査し、{files} 個のファイルに {count} 件の違反が見つかりました。"
        )
    }
}
