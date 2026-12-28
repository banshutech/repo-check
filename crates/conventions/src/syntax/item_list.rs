use super::ParsedFile;
use syn::Item;

pub struct ItemList<'ast> {
    pub items: &'ast [Item],
    pub is_whole_file: bool,
}

impl<'ast> ParsedFile<'ast> {
    pub fn item_lists(&self) -> Vec<ItemList<'ast>> {
        let mut found = Vec::new();
        found.push(ItemList {
            items: &self.ast.items,
            is_whole_file: true,
        });
        collect_inline_modules(&self.ast.items, &mut found);
        found
    }
}

fn collect_inline_modules<'ast>(items: &'ast [Item], found: &mut Vec<ItemList<'ast>>) {
    for item in items {
        if let Item::Mod(child) = item
            && let Some((_, items)) = &child.content
        {
            found.push(ItemList {
                items,
                is_whole_file: false,
            });
            collect_inline_modules(items, found);
        }
    }
}
