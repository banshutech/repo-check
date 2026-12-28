use crate::syntax::{ParsedFile, types};
use crate::violation::Violation;
use syn::{Ident, Item};

pub fn check(file: &ParsedFile<'_>) -> Vec<Violation> {
    let nodes = &file.nodes;
    let definitions = nodes.type_definitions().into_iter();
    let own_types: Vec<&Ident> = definitions.map(|definition| definition.name).collect();
    let mut violations = Vec::new();
    let lists = file.item_lists().into_iter();
    let items = lists.flat_map(|list| list.items);
    for item in items {
        let Item::Fn(function) = item else {
            continue;
        };
        let name = function.sig.ident.to_string();
        let name = name.strip_prefix("try_").unwrap_or(&name);
        let is_constructor = name == "new" || name.starts_with("new_");
        let returned = types::return_type(&function.sig.output).map(types::constructed_type);
        if let Some(made) = returned.and_then(types::local_name)
            && is_constructor
            && own_types.contains(&made)
            && !file.is_test_code(function.sig.ident.span())
        {
            let message =
                format!("コンストラクタが型の外にあります。`impl {made}` に移動してください。");
            violations.push(file.violation_at(function.sig.ident.span(), &message));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::sample_report;

    #[test]
    fn constructors_belong_to_their_type() {
        let code = r"
            struct Server;
            fn new_server() -> Server { Server }
            fn try_new_server() -> Result<Server, E> { f() }
            fn new_id() -> u32 { 1 }
            fn new_other() -> other::Server { f() }
            impl Server { fn new() -> Server { fn new_inner() -> Server { Server } new_inner() } }
            fn new_shared_server() -> Arc<Server> { f() }
            #[cfg(test)]
            mod tests { fn new_server() -> Server { Server } }
        ";
        assert_eq!(sample_report::lines(code, "free-constructor"), [2, 3, 7]);
    }
}
