use crate::syntax::{ParsedFile, attributes, imports};
use crate::violation::Violation;
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Ident, Item};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for list in file.item_lists() {
        let mut last = Rank::ExternCrate;
        let mut last_name = String::new();
        for item in list.items {
            let Some(rank) = rank(item) else {
                continue;
            };
            let name = declared_name(item);
            if rank < last && !imports_own_macro(item, list.items) {
                let message =
                    "並び順が違います。`extern crate`、`use`、`mod`、その他の順に並べてください。";
                violations.push(file.violation_at(item.span(), message));
            } else if rank == last && last_name > name {
                violations.push(
                    file.violation_at(item.span(), "名前順になっていません。並べ替えてください。"),
                );
            }
            if rank >= last {
                last = rank;
                last_name = name;
            }
        }
    }
    violations
}

fn declared_name(item: &Item) -> String {
    if let Item::ExternCrate(item) = item {
        item.ident.to_string()
    } else if let Item::Mod(module) = item
        && module.content.is_none()
    {
        module.ident.unraw().to_string()
    } else {
        String::new()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    ExternCrate,
    Use,
    Module,
    Other,
}

fn rank(item: &Item) -> Option<Rank> {
    if let Item::ExternCrate(item) = item {
        (!attributes::contains(&item.attrs, "macro_use")).then_some(Rank::ExternCrate)
    } else if let Item::Mod(module) = item {
        let is_declaration = module.content.is_none();
        let rank = if is_declaration {
            Rank::Module
        } else {
            Rank::Other
        };
        (!attributes::contains(&module.attrs, "macro_use")).then_some(rank)
    } else if let Item::Macro(call) = item {
        call.ident.is_some().then_some(Rank::Other)
    } else if matches!(item, Item::Use(_)) {
        Some(Rank::Use)
    } else {
        Some(Rank::Other)
    }
}

fn imports_own_macro(item: &Item, items: &[Item]) -> bool {
    let Item::Use(item) = item else {
        return false;
    };
    let is_macro = |name: &String| {
        let has_name = |ident: &Ident| ident == name;
        let mut items = items.iter();
        items.any(
            |item| matches!(item, Item::Macro(item) if item.ident.as_ref().is_some_and(has_name)),
        )
    };
    imports::list(&item.tree).iter().all(|import| {
        import.name.is_some() && matches!(import.path.names(), [name] if is_macro(name))
    })
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn declarations_come_in_a_fixed_order() {
        let code = r"
            use std::fmt;
            extern crate alloc;
            mod a;
            use std::io;
            const X: u8 = 1;
            mod b;
            mod c {
                fn f() {}
                use std::fmt;
            }
            mod d { mod x8; mod x16; }
            mod e { extern crate std; extern crate alloc; }
        ";
        assert_eq!(
            sample_report::lines(code, "unordered-item"),
            [2, 4, 6, 9, 11, 12]
        );
    }

    #[test]
    fn items_for_macros_may_stand_anywhere() {
        let code = r"
            #[macro_use]
            mod macros;
            #[macro_use]
            extern crate alloc;
            use std::fmt;
            macro_rules! m { () => {}; }
            pub(crate) use m;
            app_descriptor!();
            macro_rules! n { () => {}; }
            pub(crate) use n;
        ";
        assert_eq!(sample_report::lines(code, "unordered-item"), [0; 0]);
    }
}
