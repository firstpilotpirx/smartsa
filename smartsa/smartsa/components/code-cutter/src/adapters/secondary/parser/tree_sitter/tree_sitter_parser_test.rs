use super::{TreeSitterParser, line};
use crate::core::application::unit_parser::UnitParser;
use crate::core::domain::code_unit::UnitKind;
use crate::core::domain::language::Language;

#[test]
fn a_row_is_one_line_lower() {
    assert_eq!(line(0), 1);
    assert_eq!(line(41), 42);
}

#[test]
fn a_comment_with_its_line_break_still_touches_the_unit() {
    let text = "// one\n// two\nfn f() {}\n";
    let units = TreeSitterParser::new().units(Language::Rust, text);
    assert_eq!((units[0].start_line, units[0].end_line), (1, 3));
}

#[test]
fn a_blank_line_stops_the_comments() {
    let text = "// far\n\n// near\nfn f() {}\n";
    let units = TreeSitterParser::new().units(Language::Rust, text);
    assert_eq!(units[0].start_line, 3);
}

#[test]
fn a_config_language_has_no_units() {
    let text = "name: shop\njobs:\n  test:\n    runs-on: ubuntu\n";
    assert_eq!(
        TreeSitterParser::new().units(Language::Yaml, text),
        Vec::new()
    );
}

#[test]
fn an_empty_text_has_no_units() {
    assert_eq!(
        TreeSitterParser::new().units(Language::Java, ""),
        Vec::new()
    );
}

/// `(header line, member lines)` of the class unit `name` of `text`.
fn outline(language: Language, text: &str, name: &str) -> (u32, Vec<u32>) {
    let units = TreeSitterParser::new().units(language, text);
    let class = units
        .iter()
        .find(|unit| unit.kind == UnitKind::Class && unit.name == name)
        .unwrap_or_else(|| panic!("no class {name} in {units:?}"));
    (class.header_line, class.member_lines.clone())
}

const JAVA_ORDER: &str = "\
/** An order. */
@Entity
public class Order {
    private int total;

    /** The sum. */
    @Override
    public int sum() {
        return 1;
    }
    // a note
    class Inner {}
}
";

#[test]
fn a_java_class_has_its_declaration_and_member_lines() {
    assert_eq!(
        outline(Language::Java, JAVA_ORDER, "Order"),
        (3, vec![4, 8, 12])
    );
}

#[test]
fn a_go_struct_has_its_declaration_and_field_lines() {
    let text = "package billing\n\n// Order is an order.\ntype Order struct {\n\t// ID is the id.\n\tID    int\n\tLines []Line\n}\n";
    assert_eq!(outline(Language::Go, text, "Order"), (4, vec![6, 7]));
}

const RUST_ORDER: &str = "\
/// An order.
#[derive(Debug)]
pub struct Order {
    /// The id.
    pub id: u32,
    lines: Vec<Line>,
}

impl Order {
    /// The total.
    #[must_use]
    pub fn total(&self) -> u32 {
        1
    }

    const MAX: u32 = 3;
}
";

#[test]
fn a_rust_struct_has_its_declaration_and_field_lines() {
    assert_eq!(
        outline(Language::Rust, RUST_ORDER, "Order"),
        (3, vec![5, 6])
    );
}

#[test]
fn a_rust_impl_block_has_its_declaration_and_item_lines() {
    let units = TreeSitterParser::new().units(Language::Rust, RUST_ORDER);
    let block = units
        .iter()
        .find(|unit| unit.kind == UnitKind::Class && unit.node_kind == "impl_item")
        .expect("the impl block");
    assert_eq!(
        (block.header_line, block.member_lines.clone()),
        (9, vec![12, 16])
    );
}

#[test]
fn a_python_class_has_its_declaration_and_member_lines() {
    let text = "@dataclass\nclass Order:\n    \"\"\"An order.\"\"\"\n\n    id: int\n\n    # The total.\n    @property\n    def total(self):\n        return 1\n\n    class Meta:\n        pass\n";
    assert_eq!(
        outline(Language::Python, text, "Order"),
        (2, vec![5, 9, 12])
    );
}

#[test]
fn a_typescript_class_has_its_declaration_and_member_lines() {
    let text = "/** An order. */\n@Entity()\nexport class Order {\n  // the id\n  private id: number;\n\n  /** The total. */\n  @Memo()\n  total(): number {\n    return 1;\n  }\n}\n";
    assert_eq!(
        outline(Language::TypeScript, text, "Order"),
        (3, vec![5, 9])
    );
}

#[test]
fn a_method_has_no_declaration_or_member_lines() {
    let units = TreeSitterParser::new().units(Language::Java, JAVA_ORDER);
    let sum = units
        .iter()
        .find(|unit| unit.name == "sum")
        .expect("the method sum");
    assert_eq!((sum.header_line, sum.member_lines.clone()), (0, Vec::new()));
}

#[test]
fn the_java_package_declaration_has_its_line() {
    let text = "// Copyright.\npackage com.acme.billing;\n\nclass Order {}\n";
    assert_eq!(
        TreeSitterParser::new().package_line(Language::Java, text),
        Some(2)
    );
}

#[test]
fn the_go_package_clause_has_its_line() {
    let text = "// Package billing bills.\n\npackage billing\n";
    assert_eq!(
        TreeSitterParser::new().package_line(Language::Go, text),
        Some(3)
    );
}

#[test]
fn a_file_with_no_package_line_has_none() {
    let parser = TreeSitterParser::new();
    assert_eq!(parser.package_line(Language::Rust, "fn f() {}\n"), None);
    assert_eq!(
        parser.package_line(Language::Java, "class Order {}\n"),
        None
    );
    assert_eq!(parser.package_line(Language::Yaml, "a: 1\n"), None);
}
