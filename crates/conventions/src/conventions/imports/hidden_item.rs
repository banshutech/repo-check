use crate::syntax::{ParsedFile, RustPath, imports};
use crate::violation::Violation;
use std::collections::BTreeSet;
use syn::ext::IdentExt;

const MESSAGE: &str = "非公開の API を使用しています。公開されている API を使用してください。";

const HIDDEN: &[&str] = &[
    "__export",
    "__internal",
    "__macro",
    "__private",
    "__rt",
    "_private",
];

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let own_modules = own_modules(file);
    let is_hidden = |path: &RustPath| is_hidden(path) && !own_modules.contains(path.root());
    let mut violations = Vec::new();
    for path in &file.nodes.paths {
        if is_hidden(&RustPath::new(path))
            && let Some(first) = path.segments.first()
        {
            violations.push(file.violation_at(first.ident.span(), MESSAGE));
        }
    }
    for item in &file.nodes.uses {
        let imports = imports::list(&item.tree);
        if imports.iter().any(|import| is_hidden(&import.path)) {
            violations.push(file.violation_at(imports::start_span(item), MESSAGE));
        }
    }
    violations
}

fn own_modules(file: &ParsedFile<'_>) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for module in &file.nodes.modules {
        names.insert(module.ident.unraw().to_string());
    }
    for import in file.nodes.imports() {
        if import.path.is_in_this_crate() {
            names.extend(import.name);
        }
    }
    names
}

fn is_hidden(path: &RustPath) -> bool {
    let is_private = |name: &String| HIDDEN.iter().any(|hidden| name.starts_with(hidden));
    !path.is_in_this_crate() && path.names().iter().skip(1).any(is_private)
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn private_modules_of_other_crates_are_off_limits() {
        let code = r"
            use serde::__private::from_utf8_lossy;
            use crate::__private::helper;
            fn f() { serde::__private::ok(); }
            pub mod __private {}
            use tracing::__macro_support::Interest;
            use std::arch::x86_64::__cpuid;
        ";
        assert_eq!(sample_report::lines(code, "hidden-item"), [1, 3, 5]);
    }

    #[test]
    fn every_name_belongs_to_a_real_crate() {
        for path in [
            "proc_macro_error2::__export::proc_macro",
            "schemars::_private::NoSerialize",
            "serde::__private::Ok",
            "tracing::__macro_support::Interest",
            "wasm_bindgen::__rt::WasmRefCell",
            "zeroize::__internal::AssertZeroize",
        ] {
            let code = format!("use {path};\n");
            assert_eq!(sample_report::lines(&code, "hidden-item"), [1], "{path}");
        }
    }

    #[test]
    fn modules_of_this_crate_are_not_hidden() {
        let code = r"
            use crate::colors;
            mod shapes;
            fn f() { shapes::__private::draw(); colors::__private::mix(); }
        ";
        assert_eq!(sample_report::lines(code, "hidden-item"), [0; 0]);
    }
}
