use proc_macro2::Span;
use syn::{ItemUse, Visibility};

pub fn start_span(item: &ItemUse) -> Span {
    visibility_span(&item.vis).unwrap_or(item.use_token.span)
}

fn visibility_span(visibility: &Visibility) -> Option<Span> {
    match visibility {
        Visibility::Public(token) => Some(token.span),
        Visibility::Restricted(restricted) => Some(restricted.pub_token.span),
        Visibility::Inherited => None,
    }
}
