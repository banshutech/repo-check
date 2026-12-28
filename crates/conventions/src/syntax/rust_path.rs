use proc_macro2::Ident;
use std::fmt::{self, Display, Formatter};
use syn::Path;
use syn::ext::IdentExt;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RustPath {
    names: Vec<String>,
}

impl RustPath {
    pub fn new(path: &Path) -> Self {
        let names = path.segments.iter().map(|segment| segment.ident.unraw());
        Self {
            names: names.map(|name| name.to_string()).collect(),
        }
    }

    pub fn child(&self, name: &Ident) -> Self {
        let mut names = self.names.clone();
        names.push(name.unraw().to_string());
        Self { names }
    }

    pub fn names(&self) -> &[String] {
        &self.names
    }

    pub fn root(&self) -> &str {
        self.names.first().map_or("", String::as_str)
    }

    pub fn last(&self) -> &str {
        self.names.last().map_or("", String::as_str)
    }

    pub fn is(&self, path: &str) -> bool {
        self.names.iter().eq(path.split("::"))
    }

    pub fn is_in_this_crate(&self) -> bool {
        matches!(self.root(), "crate" | "self" | "super" | "Self")
    }
}

pub fn path_is(path: &Path, name: &str) -> bool {
    RustPath::new(path).is(name)
}

pub fn last_name_is(path: &Path, name: &str) -> bool {
    let last = path.segments.last();
    last.is_some_and(|segment| segment.ident == name)
}

impl Display for RustPath {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.names.join("::"))
    }
}
