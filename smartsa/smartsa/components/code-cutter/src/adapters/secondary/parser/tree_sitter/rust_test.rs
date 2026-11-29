use crate::adapters::secondary::parser::tree_sitter::tree_sitter_parser::TreeSitterParser;
use crate::core::application::unit_parser::UnitParser;
use crate::core::domain::code_unit::UnitKind;
use crate::core::domain::language::Language;

#[test]
fn an_impl_block_is_named_after_its_type() {
    let text = "impl<T> Display for Wrap<T> {}\n";
    let units = TreeSitterParser::new().units(Language::Rust, text);
    let found: Vec<_> = units.iter().map(|u| (u.kind, u.name.as_str())).collect();
    assert_eq!(found, [(UnitKind::Class, "Wrap<T>")]);
}

#[test]
fn a_fn_in_an_impl_has_its_signature_without_attribute_or_body() {
    let text =
        "impl Order {\n    #[inline]\n    pub fn total(&self) -> u32 {\n        1\n    }\n}\n";
    let units = TreeSitterParser::new().units(Language::Rust, text);
    let total = units.iter().find(|u| u.name == "total").unwrap();
    assert_eq!(total.signature, "pub fn total(&self) -> u32");
}

#[test]
fn a_rust_file_declares_no_package() {
    assert_eq!(
        TreeSitterParser::new().package(Language::Rust, "fn f() {}\n"),
        ""
    );
}

#[test]
fn an_attribute_starts_the_item() {
    let text = "// far\n\n#[test]\nfn check() {}\n";
    let units = TreeSitterParser::new().units(Language::Rust, text);
    assert_eq!(units[0].start_line, 3);
}
