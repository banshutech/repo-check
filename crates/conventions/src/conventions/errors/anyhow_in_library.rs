use crate::sources::FileKind;
use crate::syntax::{ParsedFile, imports};
use crate::violation::Violation;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    if file.place.kind != FileKind::Library {
        return Vec::new();
    }
    let mut spans = Vec::new();
    for item in &file.nodes.uses {
        let mut imports = imports::list(&item.tree).into_iter();
        if imports.any(|import| import.path.root() == "anyhow") {
            spans.push(imports::start_span(item));
        }
    }
    for path in &file.nodes.paths {
        if let Some(first) = path.segments.first()
            && first.ident == "anyhow"
            && path.segments.len() > 1
        {
            spans.push(first.ident.span());
        }
    }
    spans.retain(|span| !file.is_test_code(*span));
    let message =
        "ライブラリで anyhow を使用しています。原因を区別できるエラー型を返してください。";
    let violations = spans.into_iter();
    violations
        .map(|span| file.violation_at(span, message))
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn a_use_names_anyhow_only_at_the_start_of_a_path() {
        let code = r#"
            use crate::{anyhow, Thing};
            use crate::anyhow::{self, Other};
            use {anyhow::Result, std::fmt};
            use anyhow as ah;
        "#;
        assert_eq!(sample_report::lines(code, "anyhow-in-library"), [3, 4]);
    }

    #[test]
    fn only_library_code_outside_tests_is_checked() {
        let example = r#"
            // file: src/lib.rs
            use anyhow::Context;
            use ::anyhow::bail;
            mod util;
            #[cfg(test)]
            mod tests {
                use anyhow::Result;
            }
            fn f() -> crate::anyhow::Thing { todo!() }
            // file: src/util.rs
            fn g() -> anyhow::Result<()> { Ok(()) }
            // file: src/main.rs
            fn main() -> anyhow::Result<()> { Ok(()) }
            // file: tests/api.rs
            use anyhow::Result;
            // file: build.rs
            fn main() -> anyhow::Result<()> { Ok(()) }
        "#;
        let found = sample_report::places(example, "anyhow-in-library");
        assert_eq!(found, ["src/lib.rs:1", "src/lib.rs:2", "src/util.rs:1"]);
    }

    #[test]
    fn tells_the_crate_from_a_module_of_the_same_name() {
        let code = r#"
            fn a(x: &anyhow::Error) { print(anyhow::anyhow!(x)); }
            fn b(x: impl ::anyhow::Trait) {}
            fn c(x: &util::anyhow::Error) {}
        "#;
        assert_eq!(sample_report::lines(code, "anyhow-in-library"), [1, 1, 2]);
    }

    #[test]
    fn anyhow_may_be_the_name_of_something_else() {
        let code = r#"
            mod anyhow;
            use eyre as anyhow;
            use a::{b::{anyhow}};
            struct Dependencies { anyhow: bool }
            fn read(anyhow: bool) -> bool { anyhow }
            fn f() -> <T as anyhow::X>::Y {}
        "#;
        assert_eq!(sample_report::lines(code, "anyhow-in-library"), [6]);
    }
}
