use crate::report::Report;
use crate::report_entry::ReportEntry;
use repository::{Repository, TextFile};

pub fn all_entries(sample: &str) -> Vec<ReportEntry> {
    let samples = testing::parse_files(sample).into_iter();
    let files = samples.map(|sample| TextFile::new(sample.path, &sample.text));
    Report::new(&Repository::from_files(files.collect())).entries
}
