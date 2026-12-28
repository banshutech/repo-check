pub use report::Report;
pub use report_entry::ReportEntry;

mod conventions;
#[cfg(test)]
mod documentation;
mod escape;
mod manifest_layout;
mod method_traits;
mod report;
mod report_entry;
#[cfg(test)]
mod sample_report;
mod sources;
mod syntax;
mod text_width;
mod version_sort;
mod violation;
