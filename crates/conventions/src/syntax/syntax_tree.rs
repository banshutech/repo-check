use super::attributes::{self, ExpandedAttribute};
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::File;

pub struct SyntaxTree {
    pub file: File,
    pub tokens: TokenStream,
    pub expanded_attributes: Vec<ExpandedAttribute>,
}

impl SyntaxTree {
    pub fn parse(text: &str) -> syn::Result<Self> {
        let file = syn::parse_file(text)?;
        let tokens = file.to_token_stream();
        Ok(Self {
            expanded_attributes: attributes::expand_in_tokens(tokens.clone()),
            tokens,
            file,
        })
    }
}
