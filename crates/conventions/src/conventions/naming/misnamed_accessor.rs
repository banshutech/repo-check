use crate::syntax::{Borrow, Function, ParsedFile, clone_methods, names, setters, tokens, types};
use crate::violation::Violation;
use syn::{Ident, Type};

const STANDARD_NAMES: &[&str] = &["as_bytes_mut", "as_deref_mut", "get_mut", "get_ref"];

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let mut violations = Vec::new();
    for function in file.nodes.functions_outside_trait_impls() {
        let name = function.name();
        if STANDARD_NAMES.contains(&name.as_str()) {
            continue;
        }
        let from_name = expected_getter_name(&function);
        let from_body = || {
            expected_mutable_getter_name(&function).or_else(|| expected_prefixed_name(&function))
        };
        if let Some(wanted) = from_name.or_else(from_body)
            && !wanted.starts_with(|first: char| first.is_ascii_digit())
        {
            let is_usable = syn::parse_str::<Ident>(&wanted).is_ok();
            let wanted = if is_usable {
                wanted
            } else {
                format!("{wanted}_")
            };
            let message =
                format!("`{name}` は規約に合わない名前です。`{wanted}` に変更してください。");
            violations.push(file.violation_at(function.signature.ident.span(), &message));
        }
    }
    violations
}

fn expected_getter_name(function: &Function<'_>) -> Option<String> {
    let name = function.name();
    let borrow = function.self_borrow()?;
    let returned = types::success_type(function.return_type()?);
    let returns_mut = matches!(returned, Type::Reference(ty) if ty.mutability.is_some());
    if function.signature.inputs.len() > 1 {
        return None;
    }
    if returns_mut && let Some(plain) = name.strip_prefix("mut_") {
        return Some(with_mut(plain));
    }
    if returns_mut && let Some(plain) = name.strip_prefix("as_") {
        let has_mut = plain == "mut" || plain.starts_with("mut_");
        let plain = plain.strip_suffix("_mut").unwrap_or(plain);
        return (!has_mut).then(|| format!("as_mut_{plain}"));
    }
    let plain = name.strip_prefix("get_")?;
    let mut other_verbs = ["and_", "or_"].iter();
    let is_other_verb = plain.is_empty() || other_verbs.any(|verb| plain.starts_with(verb));
    let does_more = function.is_async() || function.is_fallible();
    let reads_on = borrow == Borrow::Mutable && !returns_mut;
    if is_other_verb || does_more || reads_on {
        return None;
    }
    let after_mut = plain.strip_prefix("mut_").filter(|_| returns_mut);
    let plain = after_mut.unwrap_or(plain);
    if returns_mut && !plain.ends_with("_mut") {
        Some(with_mut(plain))
    } else {
        Some(plain.to_owned())
    }
}

fn expected_mutable_getter_name(function: &Function<'_>) -> Option<String> {
    let name = plain_name(&function.name());
    let field = body_text(function)?;
    let field = field.strip_prefix("&mut self.")?;
    let has_mut = name.split('_').any(|word| word == "mut");
    (names::is_snake_case(field) && !has_mut).then(|| with_mut(&name))
}

fn with_mut(name: &str) -> String {
    format!("{}_mut", name.trim_end_matches('_'))
}

fn expected_prefixed_name(function: &Function<'_>) -> Option<String> {
    function.self_borrow()?;
    let name = plain_name(&function.name());
    let body = body_text(function)?;
    let returns = function.return_type().is_some();
    let (prefix, field) = match function.named_parameters().as_slice() {
        [] if returns => ("take", taken_field(&body)?),
        [value] => {
            let value = plain_name(&value.name);
            let set = set_field(&body, &value).map(|field| ("set", field));
            let with = called_with_field(&body, &value).map(|field| ("with", field));
            let replace = replaced_field(&body, &value).map(|field| ("replace", field));
            set.or(with).or(replace.filter(|_| returns))?
        }
        _ => return None,
    };
    let has_prefix = name.starts_with(&format!("{prefix}_"));
    let is_about_field = format!("_{name}_").contains(&format!("_{field}_"));
    let is_wrong = is_about_field && names::is_snake_case(field) && !has_prefix;
    is_wrong.then(|| format!("{prefix}_{field}"))
}

fn plain_name(text: &str) -> String {
    text.replace("r#", "")
}

fn body_text(function: &Function<'_>) -> Option<String> {
    let body = tokens::compact_text(function.only_expression()?);
    Some(plain_name(&body))
}

fn set_field<'body>(body: &'body str, parameter: &str) -> Option<&'body str> {
    let (field, value) = setters::field_and_value(body)?;
    let conversion = value.strip_prefix(parameter)?;
    let is_converted = matches!(conversion, "" | ".into()" | ".to_string()");
    (is_converted || clone_methods::cloned_source(value) == Some(parameter)).then_some(field)
}

fn taken_field(body: &str) -> Option<&str> {
    let taken = body
        .strip_prefix("self.")
        .and_then(|rest| rest.strip_suffix(".take()"));
    let moved = body.strip_prefix("mem::take(&mut self.");
    taken.or_else(|| moved.and_then(|rest| rest.strip_suffix(')')))
}

fn called_with_field<'body>(body: &'body str, function: &str) -> Option<&'body str> {
    let argument = body.strip_prefix(function)?.strip_prefix("(&")?;
    let argument = argument.strip_prefix("mut ").unwrap_or(argument);
    argument.strip_prefix("self.")?.strip_suffix(')')
}

fn replaced_field<'body>(body: &'body str, value: &str) -> Option<&'body str> {
    let method = body.strip_prefix("self.");
    let method = method.and_then(|rest| rest.strip_suffix(&format!(".replace({value})")));
    let function = body.strip_prefix("mem::replace(&mut self.");
    method.or_else(|| function.and_then(|rest| rest.strip_suffix(&format!(",{value})"))))
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    const ID: &str = "misnamed-accessor";

    #[test]
    fn getters_do_not_start_with_get() {
        let code = r"
            impl S {
                fn get_a(&self) -> u8 { 1 }
                fn get_b(&mut self) -> &mut B { self.b() }
                fn get_u8(&mut self) -> u8 { self.read() }
                fn get_mut(&mut self) -> &mut B { self.b() }
                fn get_by(&self, key: u8) -> u8 { 1 }
                fn get_file(&self) -> Result<u8, E> { f() }
                async fn get_page(&self) -> u8 { 1 }
                fn get_type(&self) -> u8 { 1 }
                fn get_2d(&self) -> u8 { 1 }
                fn get_or_init(&self) -> &u8 { f() }
                fn get_c(&mut self) -> Option<&mut u8> { f() }
                fn get() -> u8 { 1 }
            }
            impl T for S {
                fn get_a(&self) -> u8 { 1 }
            }
            trait T {
                fn get_c(&self) -> u8;
            }
        ";
        assert_eq!(sample_report::lines(code, ID), [2, 3, 9, 12, 19]);
    }

    #[test]
    fn the_body_tells_what_an_accessor_does() {
        let code = r"
            impl S {
                fn log(&mut self) -> &mut Log { &mut self.log }
                fn clear_log(&mut self) -> Option<Log> { self.log.take() }
                fn log_out(&mut self) -> Vec<u8> { mem::take(&mut self.log) }
                fn log_level(&mut self, level: u8) { self.level = level; }
                fn inspect_log(&self, look: impl FnOnce(&Log)) { look(&self.log) }
                fn swap_log(&mut self, log: Log) -> Log { mem::replace(&mut self.log, log) }
                fn get_mut_log(&mut self) -> &mut Log { self.find() }
                fn as_log(&mut self) -> &mut Log { &mut self.log }
                fn r#type(&mut self) -> &mut Log { &mut self.r#type }
                fn change_name(&mut self, name: &str) { self.name = name.to_owned(); }
                fn setup_log(&mut self, log: Log) { self.log = log; }
                fn change_size(&mut self, size: u8) { self.size = Some(size.into()); }
            }
        ";
        let found = sample_report::messages(code, ID);
        let names = [
            "log_mut",
            "take_log",
            "take_log",
            "set_level",
            "with_log",
            "replace_log",
            "log_mut",
            "as_mut_log",
            "type_mut",
            "set_name",
            "set_log",
            "set_size",
        ];
        assert_eq!(found.len(), names.len(), "{found:?}");
        for (message, name) in found.iter().zip(names) {
            assert!(message.contains(&format!("。`{name}`")), "{message}");
        }
    }

    #[test]
    fn well_named_accessors_and_other_verbs_pass() {
        let code = r"
            impl S {
                fn log_mut(&mut self) -> &mut Log { &mut self.log }
                fn take_log(&mut self) -> Option<Log> { self.log.take() }
                fn seed(&mut self, value: u8) { self.state = value; }
                fn set_level(&mut self, level: u8) { self.level = level; }
                fn with_log(&self, look: impl FnOnce(&Log)) { look(&self.log) }
                fn resize(&mut self, size: u8) { self.size = size; }
                fn grow_size(&mut self, by: u8) { self.size = limit(by); }
                fn visit(&self, look: impl Fn(&Node)) { look(&self.root) }
                fn clear_log(&mut self) { self.log.take(); }
                fn put_back(&mut self, item: Log) { self.top.replace(item); }
            }
        ";
        assert_eq!(sample_report::lines(code, ID), [0; 0]);
    }

    #[test]
    fn mut_stands_where_the_type_has_it() {
        let code = r"
            impl S {
                fn as_slice_mut(&mut self) -> &mut [u8] { f() }
                fn mut_first(&mut self) -> &mut u8 { f() }
                fn as_mut_slice(&mut self) -> &mut [u8] { f() }
            }
        ";
        assert_eq!(sample_report::lines(code, ID), [2, 3]);
    }

    #[test]
    fn a_suggested_name_is_one_that_people_write() {
        let code = r"
            impl S {
                fn type_(&mut self) -> &mut String { &mut self.type_ }
                fn as_slice(&mut self) -> &mut [u8] { self.items.as_mut_slice() }
                fn as_mut_slice(&mut self) -> &mut [u8] { self.items.as_mut_slice() }
                fn get_and_reset(&self) -> u8 { self.count.swap(0) }
                fn get_page(&self) -> impl Future<Output = u8> + Send { self.load() }
                fn get_boxed(&self) -> BoxFuture<'_, u8> { self.load() }
            }
        ";
        let messages = sample_report::messages(code, "misnamed-accessor");
        let [first, second] = messages.as_slice() else {
            panic!("two names are wrong: {messages:?}");
        };
        assert!(first.contains("`type_mut`"), "{first}");
        assert!(second.contains("`as_mut_slice`"), "{second}");
    }
}
