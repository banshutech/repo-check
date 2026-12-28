#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilePlace {
    pub is_crate_root: bool,
    pub is_test: bool,
}
