use super::attributes::ExpandedAttribute;
use super::{attributes, nodes};
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{Expr, File};

pub struct SyntaxTree {
    pub file: File,
    pub tokens: TokenStream,
    pub expanded_attributes: Vec<ExpandedAttribute>,
    pub macro_arguments: Vec<Expr>,
}

impl SyntaxTree {
    pub fn parse(text: &str) -> syn::Result<Self> {
        let file = syn::parse_file(text)?;
        let tokens = file.to_token_stream();
        Ok(Self {
            expanded_attributes: attributes::expand_in_tokens(tokens.clone()),
            macro_arguments: nodes::find_macro_arguments(&file),
            tokens,
            file,
        })
    }
}
