use super::attributes::ExpandedAttribute;
use super::{Nodes, SyntaxTree};
use crate::violation::Violation;
use proc_macro2::{LineColumn, Span, TokenStream};
use repository::{LineNumber, TextFile};
use std::path::Path;

pub struct ParsedFile<'ast> {
    pub path: &'ast Path,
    pub text: &'ast str,
    pub tokens: &'ast TokenStream,
    pub nodes: Nodes<'ast>,
    pub expanded_attributes: &'ast [ExpandedAttribute],
}

impl<'ast> ParsedFile<'ast> {
    pub fn new(file: &'ast TextFile, tree: &'ast SyntaxTree) -> Self {
        Self {
            path: &file.path,
            text: &file.text,
            tokens: &tree.tokens,
            expanded_attributes: &tree.expanded_attributes,
            nodes: Nodes::collect_from(&tree.file),
        }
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
