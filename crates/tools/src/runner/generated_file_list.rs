use crate::definition::generated_file::GeneratedFile;
use crate::rust;

pub fn list_generated_files() -> Vec<GeneratedFile> {
    rust::checks::list_generated_files()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_is_generated_once() {
        let files = list_generated_files();
        let mut names: Vec<&str> = files.iter().map(|file| file.name.as_str()).collect();
        names.sort_unstable();
        let expected = ["deny.toml", "rustfmt.toml"];
        assert_eq!(names, expected);
    }
}
