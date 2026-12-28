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

    pub fn ends_with(&self, path: &str) -> bool {
        let wanted: Vec<&str> = path.split("::").collect();
        let start = self.names.len().checked_sub(wanted.len());
        start.is_some_and(|start| self.names[start..] == wanted)
    }

    pub fn is_in_this_crate(&self) -> bool {
        matches!(self.root(), "crate" | "self" | "super" | "Self")
    }

    pub fn inside_standard_library(&self) -> Option<String> {
        let (root, rest) = self.names.split_first()?;
        matches!(root.as_str(), "std" | "core" | "alloc").then(|| rest.join("::"))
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

#[cfg(test)]
mod tests {
    use super::*;

    fn path(text: &str) -> RustPath {
        RustPath::new(&syn::parse_str(text).expect("the text is a path"))
    }

    #[test]
    fn whole_names_are_compared() {
        assert!(path("a::r#type").is("a::type") && !path("a::b").is("b"));
        assert!(path("a::b::c").ends_with("b::c") && !path("a::bc").ends_with("c"));
        assert!(!path("c").ends_with("b::c"));
        assert_eq!(path("a::b").to_string(), "a::b");
    }

    #[test]
    fn the_root_tells_whose_path_it_is() {
        assert!(path("super::a").is_in_this_crate() && !path("a::crate_").is_in_this_crate());
        let inside = path("core::fmt::Write").inside_standard_library();
        assert_eq!(inside.as_deref(), Some("fmt::Write"));
        assert_eq!(path("standard::fmt").inside_standard_library(), None);
    }
}
