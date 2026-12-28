use super::rust_path;
use syn::ItemImpl;

pub fn implements(item: &ItemImpl, name: &str) -> bool {
    let path = item.trait_.as_ref().map(|(path, _)| path);
    path.is_some_and(|path| rust_path::last_name_is(path, name))
}
