use crate::syntax::{Function, ParsedFile, tokens};
use crate::violation::Violation;
use syn::Type;
use syn::spanned::Spanned;

const IO_TRAITS: &[&str] = &["io::BufRead", "io::Read", "io::Seek", "io::Write"];

const KEPT_BY_MUT_REFERENCES: &[&str] = &["?Sized", "Send", "Sync"];

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let io_names = names_of_io_traits(file);
    let mut violations = Vec::new();
    for function in file.nodes.functions_outside_trait_impls() {
        for parameter in function.typed_parameters() {
            if borrows_io(&function, &parameter.ty, &io_names) {
                let message = "`Read` や `Write` を `&mut` で受け取っています。値か `&mut dyn` で受け取ってください。";
                violations.push(file.violation_at(parameter.ty.span(), message));
            }
        }
    }
    violations
}

fn names_of_io_traits(file: &ParsedFile<'_>) -> Vec<String> {
    let mut names = Vec::new();
    for import in file.nodes.imports() {
        let path = import.path.inside_standard_library();
        if path.is_some_and(|path| IO_TRAITS.contains(&path.as_str())) {
            names.extend(import.name);
        }
    }
    names
}

fn borrows_io<'ast>(function: &Function<'ast>, ty: &'ast Type, io_names: &[String]) -> bool {
    let Type::Reference(reference) = ty else {
        return false;
    };
    let bounds = function.bounds_of(&reference.elem).into_iter();
    let mut bounds: Vec<String> = bounds.map(tokens::compact_text).collect();
    bounds.retain(|bound| !KEPT_BY_MUT_REFERENCES.contains(&bound.as_str()));
    let is_io = |bound: &String| io_names.contains(bound);
    reference.mutability.is_some() && !bounds.is_empty() && bounds.iter().all(is_io)
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn standard_readers_and_writers_are_taken_by_value() {
        let code = r"
            use bus::Read as BusRead;
            use std::io::{Read, Write};
            fn a<R: Read>(reader: &mut R) {}
            fn b(writer: &mut impl Write) {}
            fn c<R: Read>(reader: R) {}
            fn d(reader: &mut dyn Read) {}
            fn e<R: Read + Clone>(reader: &mut R) {}
            fn f(reader: &mut impl BusRead) {}
            fn h<R>(reader: &mut R) where R: Read {}
            fn g<W: Write + ?Sized + Send>(writer: &mut W) {}
            fn i(writer: &mut dyn Write) { i(writer) }
            trait T { fn k(writer: &mut impl Write); }
            impl T for S { fn k(writer: &mut impl Write) {} }
        ";
        assert_eq!(sample_report::lines(code, "borrowed-io"), [3, 4, 9, 10, 12]);
    }
}
