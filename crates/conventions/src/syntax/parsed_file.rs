use super::attributes::ExpandedAttribute;
use super::test_code::TestCode;
use super::{Nodes, SyntaxTree};
use crate::sources::{FilePlace, PublicMethod, SourceIndex, TraitImpl};
use crate::violation::Violation;
use proc_macro2::{LineColumn, Span, TokenStream};
use repository::{LineNumber, TextFile};
use std::path::Path;
use syn::{File, Ident};

pub struct ParsedFile<'ast> {
    pub path: &'ast Path,
    pub text: &'ast str,
    pub tokens: &'ast TokenStream,
    pub ast: &'ast File,
    pub nodes: Nodes<'ast>,
    pub expanded_attributes: &'ast [ExpandedAttribute],
    pub place: FilePlace,
    pub package_methods: &'ast [PublicMethod],
    own_impls: &'ast [TraitImpl],
    package_impls: &'ast [TraitImpl],
    test_code: TestCode,
}

impl<'ast> ParsedFile<'ast> {
    pub fn new(file: &'ast TextFile, tree: &'ast SyntaxTree, index: &'ast SourceIndex<'_>) -> Self {
        let place = index.place_of(&file.path);
        Self {
            path: &file.path,
            text: &file.text,
            tokens: &tree.tokens,
            expanded_attributes: &tree.expanded_attributes,
            ast: &tree.file,
            nodes: Nodes::collect_from(&tree.file, &tree.macro_arguments),
            place,
            package_methods: index.public_methods_near(&file.path),
            own_impls: index.trait_impls_in(&file.path),
            package_impls: index.trait_impls_near(&file.path),
            test_code: TestCode::find(&tree.file, place.is_test),
        }
    }

    pub fn text_without_shebang(&self) -> &str {
        let shebang = self.ast.shebang.as_deref().unwrap_or_default();
        self.text.strip_prefix(shebang).unwrap_or(self.text)
    }

    pub fn is_test_code(&self, span: Span) -> bool {
        self.test_code.contains(span)
    }

    pub fn implements(&self, type_name: &Ident, trait_name: &str) -> bool {
        let is_defined_here = self
            .nodes
            .type_definitions()
            .iter()
            .any(|definition| definition.name == type_name);
        let is_this =
            |found: &TraitImpl| *type_name == found.type_name && found.trait_name == trait_name;
        self.own_impls.iter().any(is_this)
            || self
                .package_impls
                .iter()
                .any(|found| is_this(found) && !(is_defined_here && found.is_beside_type))
    }

    pub fn violation_at(&self, span: Span, message: &str) -> Violation {
        self.violation_at_position(span.start(), message)
    }

    pub fn violation_at_position(&self, position: LineColumn, message: &str) -> Violation {
        Violation {
            path: self.path.to_owned(),
            line: LineNumber::new(position.line),
            column: position.column + 1,
            message: message.to_owned(),
        }
    }

    pub fn violation_on_line(&self, line: LineNumber, message: &str) -> Violation {
        Violation::on_line(self.path, line, message)
    }
}
