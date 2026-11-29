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
