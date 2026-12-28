use super::{ParsedFile, TypeDefinition, attributes, rust_path};
use syn::ext::IdentExt;
use syn::{Attribute, Field, Fields, Ident, Meta, MetaList};

pub struct ErrorCase<'ast> {
    pub name: &'ast Ident,
    pub message_attribute: Option<MetaList>,
    pub fields: &'ast Fields,
}

pub fn is_error_type(file: &ParsedFile<'_>, definition: &TypeDefinition<'_>) -> bool {
    let is_named_error = definition.name.to_string().ends_with("Error");
    let is_error = is_named_error || file.implements(definition.name, "Error");
    is_error && !file.is_test_code(definition.name.span())
}

pub fn list_error_cases<'ast>(file: &ParsedFile<'ast>) -> Vec<ErrorCase<'ast>> {
    let nodes = &file.nodes;
    let mut definitions = nodes.type_definitions();
    definitions.retain(|definition| is_error_type(file, definition));
    let is_error = |name: &Ident| definitions.iter().any(|definition| definition.name == name);
    let mut found = Vec::new();
    let structs = nodes.structs.iter().filter(|item| is_error(&item.ident));
    for item in structs {
        found.push(ErrorCase {
            name: &item.ident,
            message_attribute: error_attribute(&item.attrs),
            fields: &item.fields,
        });
    }
    let enums = nodes.enums.iter().filter(|item| is_error(&item.ident));
    for item in enums {
        let shared = error_attribute(&item.attrs);
        found.extend(item.variants.iter().map(|variant| ErrorCase {
            name: &variant.ident,
            message_attribute: error_attribute(&variant.attrs).or_else(|| shared.clone()),
            fields: &variant.fields,
        }));
    }
    found
}

fn error_attribute(attributes: &[Attribute]) -> Option<MetaList> {
    let mut metas = attributes::expand(attributes).into_iter();
    metas.find_map(|meta| match meta {
        Meta::List(list) if rust_path::path_is(&list.path, "error") => Some(list),
        Meta::List(_) | Meta::Path(_) | Meta::NameValue(_) => None,
    })
}

pub fn source_keys(fields: &Fields) -> Vec<String> {
    let mut marked = Vec::new();
    let mut named = Vec::new();
    for (index, field) in fields.iter().enumerate() {
        let key = match &field.ident {
            Some(name) => name.unraw().to_string(),
            None => index.to_string(),
        };
        if has_marker(field, "from") || has_marker(field, "source") {
            marked.push(key);
        } else if key == "source" {
            named.push(key);
        }
    }
    if marked.is_empty() { named } else { marked }
}

fn has_marker(field: &Field, name: &str) -> bool {
    let mut attributes = field.attrs.iter();
    attributes.any(
        |attribute| matches!(&attribute.meta, Meta::Path(path) if rust_path::path_is(path, name)),
    )
}
