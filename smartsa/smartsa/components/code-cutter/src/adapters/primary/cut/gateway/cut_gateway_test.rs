use super::CutGateway;
use crate::CodeCutterConfig;
use crate::adapters::primary::cut::gateway::piece_view::PieceView;
use crate::adapters::primary::cut::gateway::source_file::SourceFile;

fn source(path: &str, text: &str) -> SourceFile {
    SourceFile {
        path: path.to_owned(),
        text: text.to_owned(),
        changed_lines: Vec::new(),
        whole_file: false,
        before_text: None,
        message: None,
    }
}

/// The method piece `name` of the file, cut as in the every-file mode.
fn method(gateway: &CutGateway, path: &str, text: &str, name: &str) -> PieceView {
    let file = SourceFile {
        whole_file: true,
        ..source(path, text)
    };
    gateway
        .cut(&[file])
        .into_iter()
        .find(|piece| piece.scope == "method" && piece.name == name)
        .unwrap_or_else(|| panic!("no method {name} in {path}"))
}

/// The name and lines of the tested piece of test `test` in `test_text`.
fn tested(
    test_path: &str,
    test_text: &str,
    test: &str,
    pair_path: &str,
    pair_text: &str,
) -> Option<(String, u32, u32)> {
    let gateway = CodeCutterConfig::gateway();
    let test = method(&gateway, test_path, test_text, test);
    gateway
        .tested_piece(&test, &source(pair_path, pair_text))
        .map(|piece| (piece.name, piece.first_line, piece.last_line))
}

const INVOICE_GO: &str = "package billing\n\nfunc Parse(s string) int {\n\treturn 1\n}\n\nfunc Format(n int) string {\n\treturn \"\"\n}\n";

#[test]
fn the_called_method_is_the_pair() {
    let test = "package billing\n\nimport \"testing\"\n\nfunc TestRead(t *testing.T) {\n\tParse(\"1\")\n}\n";
    assert_eq!(
        tested(
            "billing/invoice_test.go",
            test,
            "TestRead",
            "billing/invoice.go",
            INVOICE_GO
        ),
        Some(("Parse".to_owned(), 3, 5))
    );
}

#[test]
fn the_pair_piece_has_the_pair_files_path_and_no_changed_lines() {
    let gateway = CodeCutterConfig::gateway();
    let test_text = "package billing\n\nfunc TestRead(t *testing.T) {\n\tParse(\"1\")\n}\n";
    let test = method(&gateway, "billing/invoice_test.go", test_text, "TestRead");
    let pair = gateway
        .tested_piece(&test, &source("billing/invoice.go", INVOICE_GO))
        .expect("a pair");
    assert_eq!(pair.path, "billing/invoice.go");
    assert_eq!(pair.scope, "method");
    assert_eq!(pair.changed_lines, Vec::<u32>::new());
    assert_eq!(pair.signature, "func Parse(s string) int");
}

#[test]
fn the_test_name_picks_among_called_methods() {
    let source_text =
        "def parse_date(s):\n    return s\n\n\ndef normalize_text(s):\n    return s\n";
    let test = "from shop import parse_date, normalize_text\n\n\ndef test_parse_date():\n    assert parse_date(normalize_text('x')) == 'x'\n";
    assert_eq!(
        tested(
            "app/test_shop.py",
            test,
            "test_parse_date",
            "app/shop.py",
            source_text
        )
        .map(|(name, _, _)| name),
        Some("parse_date".to_owned())
    );
}

#[test]
fn the_longest_called_name_wins_when_the_test_name_holds_none() {
    let test = "package billing\n\nfunc TestRead(t *testing.T) {\n\tFormat(Parse(\"1\"))\n}\n";
    assert_eq!(
        tested(
            "billing/invoice_test.go",
            test,
            "TestRead",
            "billing/invoice.go",
            INVOICE_GO
        )
        .map(|(name, _, _)| name),
        Some("Format".to_owned())
    );
}

#[test]
fn a_called_test_is_not_the_pair() {
    let file = "fn total() -> u32 {\n    1\n}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    fn prepare_fixture_data() {}\n\n    #[test]\n    fn check_sum() {\n        prepare_fixture_data();\n        total();\n    }\n}\n";
    assert_eq!(
        tested("src/order.rs", file, "check_sum", "src/order.rs", file).map(|(name, _, _)| name),
        Some("total".to_owned())
    );
}

#[test]
fn a_go_test_function_is_not_the_pair() {
    let pair = "package billing\n\nfunc TestSetup(t *testing.T) {\n}\n\nfunc Total() int {\n\treturn 1\n}\n";
    let test = "package billing\n\nfunc TestTotal(t *testing.T) {\n\tTestSetup(t)\n\tTotal()\n}\n";
    assert_eq!(
        tested(
            "billing/invoice_test.go",
            test,
            "TestTotal",
            "billing/invoice.go",
            pair
        )
        .map(|(name, _, _)| name),
        Some("Total".to_owned())
    );
}

#[test]
fn no_called_method_gives_no_pair() {
    let test = "package billing\n\nfunc TestRead(t *testing.T) {\n\tt.Log(\"ok\")\n}\n";
    assert_eq!(
        tested(
            "billing/invoice_test.go",
            test,
            "TestRead",
            "billing/invoice.go",
            INVOICE_GO
        ),
        None
    );
}

#[test]
fn pair_candidates_use_the_language_conventions() {
    let gateway = CodeCutterConfig::gateway();
    assert_eq!(
        gateway.pair_candidates("billing/invoice_test.go", "go", None),
        ["billing/invoice.go"]
    );
}

/// The package piece of `folder` holding `files` as `(path, text)`.
fn package_piece(folder: &str, files: &[(&str, &str)]) -> Option<PieceView> {
    let sources: Vec<SourceFile> = files
        .iter()
        .map(|(path, text)| source(path, text))
        .collect();
    CodeCutterConfig::gateway().package_piece(folder, &sources)
}

const INVOICE_JAVA: &str = "package com.acme.billing;\n\n/** An invoice. */\npublic class Invoice {\n    int total() {\n        return 1;\n    }\n}\n";
const ORDER_JAVA: &str = "package com.acme.billing;\n\nfinal class Order {\n}\n";
const BILLING: &str = "src/main/java/com/acme/billing";

#[test]
fn a_package_piece_lists_each_file_and_its_class_declarations_in_path_order() {
    let piece = package_piece(
        BILLING,
        &[
            (&format!("{BILLING}/Order.java"), ORDER_JAVA),
            (&format!("{BILLING}/Invoice.java"), INVOICE_JAVA),
        ],
    )
    .expect("a package piece");
    assert_eq!(
        piece.text,
        "// Invoice.java\npublic class Invoice {\n// Order.java\nfinal class Order {"
    );
    assert_eq!((piece.first_line, piece.last_line), (1, 4));
    assert_eq!(piece.changed_lines, [1, 2, 3, 4]);
}

#[test]
fn a_package_piece_has_only_its_package() {
    let piece = package_piece(
        &format!("{BILLING}/"),
        &[(&format!("{BILLING}/Invoice.java"), INVOICE_JAVA)],
    )
    .expect("a package piece");
    assert_eq!(piece.path, format!("{BILLING}/"));
    assert_eq!(piece.scope, "package");
    assert_eq!(piece.language, "java");
    assert_eq!(piece.name, "com.acme.billing");
    assert_eq!(piece.package, "com.acme.billing");
    assert_eq!(piece.place, "com.acme.billing");
    assert_eq!(
        (
            piece.class.as_str(),
            piece.function.as_str(),
            piece.signature.as_str()
        ),
        ("", "", "")
    );
    assert_eq!(
        (piece.before, piece.message, piece.short),
        (None, None, None)
    );
}

#[test]
fn a_go_package_piece_lists_outermost_functions_by_signature() {
    let text = "package billing\n\ntype Order struct {\n\tID int\n}\n\nfunc (o *Order) Total() int {\n\treturn 1\n}\n\nfunc Parse(s string) int {\n\treturn 1\n}\n";
    let piece = package_piece("internal/bill", &[("internal/bill/order.go", text)])
        .expect("a package piece");
    assert_eq!(piece.name, "billing");
    assert_eq!(
        piece.text,
        "// order.go\ntype Order struct {\nfunc (o *Order) Total() int\nfunc Parse(s string) int"
    );
}

#[test]
fn package_names_per_language() {
    let name = |folder: &str, path: &str, text: &str| {
        package_piece(folder, &[(path, text)]).map(|piece| piece.name)
    };
    assert_eq!(
        name(
            "internal/bill",
            "internal/bill/order.go",
            "package billing\n\nfunc Total() int {\n\treturn 1\n}\n"
        ),
        Some("billing".to_owned())
    );
    assert_eq!(
        name(
            "src/billing",
            "src/billing/order.rs",
            "pub fn total() -> u32 {\n    1\n}\n"
        ),
        Some("billing".to_owned())
    );
    assert_eq!(
        name(
            "src/acme/billing",
            "src/acme/billing/order.py",
            "def total():\n    return 1\n"
        ),
        Some("acme.billing".to_owned())
    );
    assert_eq!(
        name(
            "src/billing",
            "src/billing/order.ts",
            "export function total(): number {\n  return 1;\n}\n"
        ),
        Some("src/billing".to_owned())
    );
}

#[test]
fn a_python_package_piece_leaves_out_nested_functions() {
    let text = "class Order:\n    def total(self):\n        return 1\n\n\ndef parse(s):\n    def inner():\n        pass\n    return s\n";
    let piece = package_piece("src/acme/billing", &[("src/acme/billing/order.py", text)])
        .expect("a package piece");
    assert_eq!(piece.text, "// order.py\nclass Order:\ndef parse(s)");
}

#[test]
fn a_config_file_gives_no_package_piece() {
    assert_eq!(
        package_piece("config", &[("config/app.yaml", "name: shop\n")]),
        None
    );
    assert_eq!(package_piece("config", &[]), None);
}

#[test]
fn the_code_language_of_a_path_is_its_settings_id() {
    let gateway = CodeCutterConfig::gateway();
    assert_eq!(
        gateway.code_language("src/billing/Invoice.java"),
        Some("java".to_owned())
    );
    assert_eq!(
        gateway.code_language("web/app.tsx"),
        Some("typescript".to_owned())
    );
}

#[test]
fn a_config_file_or_an_unknown_extension_has_no_code_language() {
    let gateway = CodeCutterConfig::gateway();
    assert_eq!(gateway.code_language("config/app.yaml"), None);
    assert_eq!(gateway.code_language("README.md"), None);
}
