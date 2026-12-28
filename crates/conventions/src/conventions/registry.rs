use super::convention::Convention;
use super::{functions, general, imports, modules, naming};

pub const SYNTAX_ERROR: &str = "syntax-error";

pub const ALL: &[Convention] = &[
    Convention::new(SYNTAX_ERROR),
    Convention::new("comment").for_files(general::comment::check),
    Convention::new("lint-suppression").for_files(general::lint_suppression::check),
    Convention::new("disabled-code").for_files(general::disabled_code::check),
    Convention::new("ignored-test").for_files(general::ignored_test::check),
    Convention::new("code-before-main").for_files(general::code_before_main::check),
    Convention::new("unstable-feature").for_files(general::unstable_feature::check),
    Convention::new("invisible-character").for_files(general::invisible_character::check),
    Convention::new("long-line").for_files(general::long_line::check),
    Convention::new("trailing-space").for_files(general::trailing_space::check),
    Convention::new("glob-import").for_files(imports::glob_import::check),
    Convention::new("glob-re-export").for_files(imports::glob_re_export::check),
    Convention::new("nested-import").for_files(imports::nested_import::check),
    Convention::new("unqualified-function").for_files(imports::unqualified_function::check),
    Convention::new("full-path").for_files(imports::full_path::check),
    Convention::new("trait-import-outside-function")
        .for_files(imports::trait_import_outside_function::check),
    Convention::new("hidden-item").for_files(imports::hidden_item::check),
    Convention::new("imported-variant").for_files(imports::imported_variant::check),
    Convention::new("unordered-item").for_files(imports::unordered_item::check),
    Convention::new("code-in-parent-module").for_files(modules::code_in_parent_module::check),
    Convention::new("misnamed-file").for_files(modules::misnamed_file::check),
    Convention::new("prelude-module").for_files(modules::prelude_module::check),
    Convention::new("path-attribute").for_files(modules::path_attribute::check),
    Convention::new("inner-attribute").for_files(modules::inner_attribute::check),
    Convention::new("misnamed-constructor").for_files(naming::misnamed_constructor::check),
    Convention::new("misnamed-accessor").for_files(naming::misnamed_accessor::check),
    Convention::new("misnamed-extension-trait").for_files(naming::misnamed_extension_trait::check),
    Convention::new("one-letter-lifetime").for_files(naming::one_letter_lifetime::check),
    Convention::new("one-letter-word").for_files(naming::one_letter_word::check),
    Convention::new("misnamed-iterator-type").for_files(naming::misnamed_iterator_type::check),
    Convention::new("misspelled-keyword").for_files(naming::misspelled_keyword::check),
    Convention::new("borrowed-container").for_files(functions::borrowed_container::check),
    Convention::new("into-parameter").for_files(functions::into_parameter::check),
    Convention::new("cloning-getter").for_files(functions::cloning_getter::check),
    Convention::new("borrowed-io").for_files(functions::borrowed_io::check),
    Convention::new("hidden-clone").for_files(functions::hidden_clone::check),
];
