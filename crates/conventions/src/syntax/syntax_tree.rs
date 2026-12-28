use super::attributes::{self, ExpandedAttribute};
use quote::ToTokens;
use syn::File;

pub struct SyntaxTree {
    pub file: File,
    pub expanded_attributes: Vec<ExpandedAttribute>,
}

impl SyntaxTree {
    pub fn parse(text: &str) -> syn::Result<Self> {
        let file = syn::parse_file(text)?;
        Ok(Self {
            expanded_attributes: attributes::expand_in_tokens(file.to_token_stream()),
            file,
        })
    }
}
