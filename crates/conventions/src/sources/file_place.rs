use repository::TargetKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilePlace {
    pub kind: FileKind,
    pub is_crate_root: bool,
    pub is_test: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Library,
    Binary,
    Other,
}

impl From<TargetKind> for FileKind {
    fn from(kind: TargetKind) -> Self {
        match kind {
            TargetKind::Library => Self::Library,
            TargetKind::Binary => Self::Binary,
            TargetKind::BuildScript
            | TargetKind::Example
            | TargetKind::Test
            | TargetKind::Bench => Self::Other,
        }
    }
}
