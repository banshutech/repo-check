use super::{rust_path, types};
use syn::{Ident, ItemImpl};

pub fn is_impl_for(item: &ItemImpl, name: &Ident) -> bool {
    types::name(&item.self_ty) == Some(name)
}

pub fn implements(item: &ItemImpl, name: &str) -> bool {
    let path = item.trait_.as_ref().map(|(path, _)| path);
    path.is_some_and(|path| rust_path::last_name_is(path, name))
}
