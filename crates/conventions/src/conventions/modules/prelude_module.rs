use crate::syntax::{ParsedFile, imports};
use crate::violation::Violation;
use syn::ext::IdentExt;

const MESSAGE: &str = "prelude の定義は禁止です。削除し、必要な名前を直接 `use` してください。";

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let nodes = &file.nodes;
    let mut violations = Vec::new();
    for module in &nodes.modules {
        if module.ident.unraw() == "prelude" {
            violations.push(file.violation_at(module.ident.span(), MESSAGE));
        }
    }
    for item in &nodes.uses {
        let imports = imports::list(&item.tree);
        let is_prelude = |name: &Option<String>| name.as_deref() == Some("prelude");
        if imports::is_re_export(item) && imports.iter().any(|import| is_prelude(&import.name)) {
            violations.push(file.violation_at(imports::start_span(item), MESSAGE));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn a_prelude_may_be_used_but_not_defined() {
        let code = r"
            pub use crate::common as prelude;
            use rayon::prelude::ParallelIterator;
            mod prelude {}
            use diesel::prelude;
            mod r#prelude;
        ";
        assert_eq!(sample_report::lines(code, "prelude-module"), [1, 3, 5]);
    }
}
