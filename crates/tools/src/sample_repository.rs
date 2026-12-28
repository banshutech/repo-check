use repository::{Repository, TextFile};

pub fn parse(sample: &str) -> Repository {
    let samples = testing::parse_files(sample).into_iter();
    let files = samples.map(|sample| TextFile::new(sample.path, &sample.text));
    Repository::from_files(files.collect())
}
