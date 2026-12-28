use crate::syntax::ParsedFile;
use crate::violation::Violation;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for definition in file.nodes.type_definitions() {
        if !definition.is_public || !file.implements(definition.name, "Iterator") {
            continue;
        }
        let type_name = definition.name.to_string();
        let methods = file.package_methods.iter();
        let makers: Vec<&str> = methods
            .filter(|method| method.returned_type == type_name && method.owner != type_name)
            .filter(|method| !method.owner.ends_with("Builder"))
            .map(|method| method.name.as_str())
            .collect();
        let type_name = type_name.to_lowercase();
        let is_named_after = |maker: &&str| type_name.ends_with(&maker.replace('_', ""));
        if let Some(maker) = makers.first()
            && !makers.iter().any(is_named_after)
        {
            let message = format!(
                "型名が、このイテレータを返す `{maker}()` と対応していません。型名を変更してください。"
            );
            violations.push(file.violation_at(definition.name.span(), &message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    const ID: &str = "misnamed-iterator-type";

    #[test]
    fn an_iterator_is_named_after_its_method() {
        let code = r"
            pub struct Walker;
            pub struct NodeIter;
            pub struct SplitN;
            pub(crate) struct Hidden;
            impl Iterator for Hidden { type Item = u8; }
            impl Iterator for SplitN { type Item = u8; }
            impl Iterator for Walker { type Item = u8; }
            impl Iterator for NodeIter { type Item = u8; }
            impl Walker { pub fn limit(self, left: u8) -> Walker { self } }
            impl Tree {
                pub fn nodes(&self) -> Walker { Walker }
                pub fn iter(&self) -> NodeIter { NodeIter }
                pub fn each(&self) -> Hidden { Hidden }
                pub fn splitn(&self) -> SplitN { SplitN }
                fn parts(&self) -> SplitN { SplitN }
            }
            pub struct Walk;
            impl Iterator for Walk { type Item = u8; }
            impl WalkBuilder { pub fn build(self) -> Walk { Walk } }
        ";
        assert_eq!(sample_report::lines(code, ID), [1]);
    }

    #[test]
    fn the_method_may_be_in_another_file_of_the_package() {
        let example = r"
            // file: src/walker.rs
            pub struct Walker;
            impl Iterator for Walker { type Item = u8; }
            // file: src/tree.rs
            impl Tree { pub fn nodes(&self) -> Walker { Walker } }
        ";
        assert_eq!(sample_report::places(example, ID), ["src/walker.rs:1"]);
    }
}
