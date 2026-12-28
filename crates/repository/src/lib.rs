pub use error::Error;
pub use line_number::LineNumber;
pub use repository::Repository;
pub use text_file::TextFile;

mod error;
pub mod file_names;
pub mod git;
mod line_number;
mod repository;
mod text_file;
