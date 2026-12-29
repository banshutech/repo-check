use crate::definition::generated_file::GeneratedFile;

pub const NAME: &str = "typescript-ignore";

pub fn no_ignored_files() -> GeneratedFile {
    GeneratedFile::new(NAME, "")
}
