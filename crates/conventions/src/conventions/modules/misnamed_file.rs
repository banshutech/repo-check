use crate::sources::FileKind;
use crate::syntax::{ParsedFile, attributes, tokens};
use crate::violation::Violation;
use syn::spanned::Spanned;
use syn::{Ident, Item, ItemMacro, Visibility};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let is_product = matches!(file.place.kind, FileKind::Library | FileKind::Binary);
    if !is_product || file.place.is_crate_root {
        return Vec::new();
    }
    let Some(name) = only_public_type(file) else {
        return Vec::new();
    };
    let wanted = normalize_name(&name.to_string());
    let path = if file.path.ends_with("mod.rs") {
        file.path.with_file_name("")
    } else {
        file.path.with_extension("")
    };
    let mut names = path.iter().rev();
    let mut next_name = || normalize_name(&names.next().unwrap_or_default().to_string_lossy());
    let (module, folder) = (next_name(), next_name());
    if [&module, &folder, &format!("{folder}{module}")].contains(&&wanted) {
        return Vec::new();
    }
    let message = format!(
        "ファイル名が公開型 `{name}` と一致していません。どちらかの名前を変更してください。"
    );
    vec![file.violation_at(name.span(), &message)]
}

fn normalize_name(name: &str) -> String {
    name.replace('_', "").to_lowercase()
}

fn is_public(item: &ItemMacro) -> bool {
    item.ident.is_none() || attributes::contains(&item.attrs, "macro_export")
}

fn only_public_type<'ast>(file: &ParsedFile<'ast>) -> Option<&'ast Ident> {
    let mut found = Vec::new();
    let mut items: Vec<&Item> = file.ast.items.iter().collect();
    items.retain(|item| !file.is_test_code(item.span()));
    for item in items {
        let (visibility, name) = match item {
            Item::Struct(item) => (&item.vis, Some(&item.ident)),
            Item::Enum(item) => (&item.vis, Some(&item.ident)),
            Item::Union(item) => (&item.vis, Some(&item.ident)),
            Item::Trait(item) => (&item.vis, Some(&item.ident)),
            Item::Const(item) => (&item.vis, None),
            Item::Fn(item) => (&item.vis, None),
            Item::Mod(item) => (&item.vis, None),
            Item::Static(item) => (&item.vis, None),
            Item::Type(item) => (&item.vis, None),
            Item::Use(item) => (&item.vis, None),
            Item::ExternCrate(item) => (&item.vis, None),
            Item::Macro(item) if is_public(item) => return None,
            Item::ForeignMod(block) if tokens::count_ident(block, "pub") > 0 => return None,
            Item::ForeignMod(_)
            | Item::Impl(_)
            | Item::Macro(_)
            | Item::TraitAlias(_)
            | Item::Verbatim(_)
            | _ => continue,
        };
        if !matches!(visibility, Visibility::Inherited) {
            found.push(name);
        }
    }
    match found.as_slice() {
        [only] => *only,
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn a_file_is_named_after_its_only_public_type() {
        let example = r#"
            // file: src/lib.rs
            pub struct Root;
            // file: src/circle.rs
            pub struct Circle;
            // file: src/web_socket.rs
            pub(crate) struct WebSocket;
            struct Private;
            // file: src/round.rs
            pub struct Ball;
            // file: src/two.rs
            pub struct One;
            pub fn make() -> One { One }
            // file: src/foreign.rs
            pub struct Handle;
            extern "C" { pub fn open(); }
            // file: src/triangle.rs
            pub struct Square;
            #[cfg(test)]
            pub fn make() -> Square { Square }
            // file: src/http/client.rs
            pub struct HttpClient;
            // file: src/shout/shout_trait.rs
            pub trait Shout {}
            // file: src/shapes/mod.rs
            pub struct Shapes;
            // file: src/ftp/client/mod.rs
            pub struct FtpClient;
            // file: src/hidden.rs
            pub struct Visible;
            pin_project! { pub struct Other; }
        "#;
        assert_eq!(
            sample_report::places(example, "misnamed-file"),
            ["src/round.rs:1", "src/triangle.rs:1"]
        );
    }
}
