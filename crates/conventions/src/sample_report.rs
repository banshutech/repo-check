use crate::report::Report;
use crate::report_entry::ReportEntry;
use repository::{Repository, TextFile};

pub fn all_entries(sample: &str) -> Vec<ReportEntry> {
    let samples = testing::parse_files(sample).into_iter();
    let files = samples.map(|sample| TextFile::new(sample.path, &sample.text));
    Report::new(&Repository::from_files(files.collect())).entries
}

pub fn entries_of(sample: &str, convention_id: &str) -> Vec<ReportEntry> {
    let entries = all_entries(sample).into_iter();
    entries
        .filter(|entry| entry.convention_id == convention_id)
        .collect()
}

pub fn lines(sample: &str, convention_id: &str) -> Vec<usize> {
    let entries = entries_of(sample, convention_id).into_iter();
    entries.map(|entry| entry.violation.line.get()).collect()
}

pub fn messages(sample: &str, convention_id: &str) -> Vec<String> {
    let entries = entries_of(sample, convention_id).into_iter();
    entries.map(|entry| entry.violation.message).collect()
}
