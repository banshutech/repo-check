use crate::syntax::{Function, ParsedFile, TypeDefinition, impls, tokens, types};
use crate::violation::Violation;
use syn::ItemImpl;

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for definition in file.nodes.type_definitions() {
        if definition.generics.type_params().next().is_some() {
            continue;
        }
        for block in &file.nodes.impls {
            if impls::is_impl_for(block, definition.name)
                && let Some(name) = find_derivable_trait(block, &definition)
            {
                let message = format!(
                    "`{name}` を手で実装しています。`#[derive({name})]` を使用してください。"
                );
                violations.push(file.violation_at(block.impl_token.span, &message));
            }
        }
    }
    violations
}

fn find_derivable_trait(block: &ItemImpl, definition: &TypeDefinition<'_>) -> Option<String> {
    let (path, _) = block.trait_.as_ref()?;
    let last = path.segments.last()?;
    if !last.arguments.is_none() {
        return None;
    }
    let name = last.ident.to_string();
    let is_derivable = match Function::list_in(block).as_slice() {
        [] => name == "Copy" || (name == "Eq" && has_only_exact_values(definition)),
        [method] => HandWrittenMethod::new(method, definition)?.is_like_derived(&name),
        _ => false,
    };
    is_derivable.then_some(name)
}

fn has_only_exact_values(definition: &TypeDefinition<'_>) -> bool {
    let mut fields = definition.fields.iter();
    fields.all(|field| {
        let is_float = types::is_any(&field.ty, &["f32", "f64"]);
        types::is_any(&field.ty, types::PRIMITIVES) && !is_float
    })
}

struct HandWrittenMethod {
    type_name: String,
    fields: Vec<String>,
    parameter: String,
    body: String,
}

impl HandWrittenMethod {
    fn new(method: &Function<'_>, definition: &TypeDefinition<'_>) -> Option<Self> {
        let body = tokens::compact_text(method.body?);
        let mut fields = Vec::new();
        for (index, field) in definition.fields.iter().enumerate() {
            let name = field.ident.as_ref().map(ToString::to_string);
            fields.push(name.unwrap_or_else(|| index.to_string()));
        }
        let parameter = method.named_parameters().into_iter().next();
        let has_fields = !fields.is_empty();
        has_fields.then_some(Self {
            type_name: definition.name.to_string(),
            fields,
            parameter: parameter.map_or_else(String::new, |parameter| parameter.name),
            body: body.strip_prefix('{')?.strip_suffix('}')?.to_owned(),
        })
    }

    fn is_like_derived(&self, trait_name: &str) -> bool {
        match trait_name {
            "Clone" => self.is_clone(),
            "Debug" => self.body == self.derived_debug(),
            "Hash" => self.body.trim_end_matches(';') == self.derived_hash(),
            "Ord" => self.body.replace(".then_with(||", ".then(") == self.derived_order(),
            "PartialEq" => self.body == self.derived_equality(),
            _ => false,
        }
    }

    fn join_fields(&self, separator: &str, write: impl Fn(&String) -> String) -> String {
        let fields: Vec<String> = self.fields.iter().map(write).collect();
        fields.join(separator)
    }

    fn is_clone(&self) -> bool {
        let mut body = self.body.replace(".clone()", "").replace(",}", "}");
        for field in &self.fields {
            for pointer in ["Arc", "Rc"] {
                let clone = format!("{pointer}::clone(&self.{field})");
                body = body.replace(&clone, &format!("self.{field}"));
            }
        }
        let named = self.join_fields(",", |field| format!("{field}:self.{field}"));
        let listed = self.join_fields(",", |field| format!("self.{field}"));
        ["Self", &self.type_name]
            .iter()
            .any(|own| body == format!("{own}{{{named}}}") || body == format!("{own}({listed})"))
    }

    fn derived_debug(&self) -> String {
        let Self {
            type_name,
            parameter,
            ..
        } = self;
        if self.fields.first().is_some_and(|field| field == "0") {
            let fields = self.join_fields("", |field| format!(".field(&self.{field})"));
            format!("{parameter}.debug_tuple(\"{type_name}\"){fields}.finish()")
        } else {
            let fields = self.join_fields("", |field| format!(".field(\"{field}\",&self.{field})"));
            format!("{parameter}.debug_struct(\"{type_name}\"){fields}.finish()")
        }
    }

    fn derived_hash(&self) -> String {
        self.join_fields(";", |field| {
            format!("self.{field}.hash({})", self.parameter)
        })
    }

    fn derived_order(&self) -> String {
        let fields = self.fields.iter();
        let comparisons =
            fields.map(|field| format!("self.{field}.cmp(&{}.{field})", self.parameter));
        let order = comparisons.reduce(|order, next| format!("{order}.then({next})"));
        order.unwrap_or_default()
    }

    fn derived_equality(&self) -> String {
        self.join_fields("&&", |field| {
            format!("self.{field}=={}.{field}", self.parameter)
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn code_that_a_derive_would_write_is_reported() {
        let code = r#"
            struct A { x: u8, y: String }
            impl Clone for A { fn clone(&self) -> Self { Self { x: self.x, y: self.y.clone() } } }
            impl PartialEq for A { fn eq(&self, o: &Self) -> bool { self.x == o.x && self.y == o.y } }
            impl Hash for A { fn hash<H: Hasher>(&self, h: &mut H) { self.x.hash(h); self.y.hash(h); } }
            struct B(u8);
            impl Clone for B { fn clone(&self) -> B { B(self.0) } }
            impl fmt::Debug for B {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.debug_tuple("B").field(&self.0).finish()
                }
            }
            impl Ord for B { fn cmp(&self, other: &Self) -> Ordering { self.0.cmp(&other.0) } }
            impl Copy for B {}
            enum C { D, E(u8) }
            impl Eq for C {}
            struct F { x: u8, y: u8, z: u8 }
            impl Ord for F {
                fn cmp(&self, other: &Self) -> Ordering {
                    self.x.cmp(&other.x).then_with(|| self.y.cmp(&other.y)).then(self.z.cmp(&other.z))
                }
            }
        "#;
        assert_eq!(
            sample_report::lines(code, "manual-derive"),
            [2, 3, 4, 6, 7, 12, 13, 15, 17]
        );
    }

    #[test]
    fn code_that_differs_from_the_derive_passes() {
        let code = r#"
            struct A { x: u8, key: String }
            impl PartialEq for A { fn eq(&self, other: &Self) -> bool { self.x == other.x } }
            impl fmt::Debug for A {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.debug_struct("A").field("x", &self.x).finish_non_exhaustive()
                }
            }
            impl PartialEq<R> for A {
                fn eq(&self, r: &R) -> bool { self.x == r.x && self.key == r.key }
            }
            impl Eq for A {}
            struct C { x: u8, y: u8 }
            impl Ord for C {
                fn cmp(&self, other: &Self) -> Ordering { self.y.cmp(&other.y).then(self.x.cmp(&other.x)) }
            }
            struct B<T> { x: Rc<T> }
            impl<T> Clone for B<T> { fn clone(&self) -> Self { Self { x: self.x.clone() } } }
        "#;
        assert_eq!(sample_report::lines(code, "manual-derive"), [0; 0]);
    }

    #[test]
    fn an_enum_is_not_compared_field_by_field() {
        let code = r"
            enum A { B, C }
            impl Hash for A { fn hash<H: Hasher>(&self, state: &mut H) {} }
        ";
        assert_eq!(sample_report::lines(code, "manual-derive"), [0; 0]);
    }
}
