use super::{ParsedFile, TypeDefinition};

pub fn is_error_type(file: &ParsedFile<'_>, definition: &TypeDefinition<'_>) -> bool {
    let is_named_error = definition.name.to_string().ends_with("Error");
    let is_error = is_named_error || file.implements(definition.name, "Error");
    is_error && !file.is_test_code(definition.name.span())
}
