//! The secondary cut gateway against the real Code cutter gateway, over
//! invented code in memory.

use code_cutter::CodeCutterConfig;
use command_line::GatewayCodeCutting;
use command_line::core::application::code_cutting::CodeCutting;
use command_line::core::domain::changed_file::ChangedFile;
use command_line::core::domain::piece::Piece;
use command_line::core::domain::scope::Scope;

const GO: &str = "package shop\n\nfunc Total(a int) int {\n\treturn a + 1\n}\n\nfunc Refund(a int) int {\n\treturn a - 1\n}\n";

fn cutting() -> GatewayCodeCutting {
    GatewayCodeCutting::new(CodeCutterConfig::gateway())
}

fn file(changed_lines: Vec<u32>, whole_file: bool) -> ChangedFile {
    ChangedFile {
        path: "shop/total.go".into(),
        text: GO.into(),
        changed_lines,
        whole_file,
        before_text: None,
        message: None,
        old_path: None,
    }
}

fn of_scope(pieces: &[Piece], scope: Scope) -> Vec<(String, u32, u32)> {
    pieces
        .iter()
        .filter(|piece| piece.scope == scope)
        .map(|piece| (piece.name.clone(), piece.first_line, piece.last_line))
        .collect()
}

#[test]
fn a_changed_line_gives_its_method_diff_and_file_pieces() {
    let pieces = cutting().cut(&[file(vec![4], false)]);
    assert_eq!(
        of_scope(&pieces, Scope::Method),
        [("Total".to_owned(), 3, 5)]
    );
    assert_eq!(of_scope(&pieces, Scope::Diff), [("Total".to_owned(), 4, 4)]);
    assert_eq!(
        of_scope(&pieces, Scope::File),
        [("total.go".to_owned(), 1, 9)]
    );
    let method = pieces
        .iter()
        .find(|piece| piece.scope == Scope::Method)
        .unwrap();
    assert_eq!(method.path, "shop/total.go");
    assert_eq!(method.language, "go");
    assert_eq!(method.changed_lines, [4]);
    assert!(method.text.starts_with("func Total"), "{}", method.text);
}

#[test]
fn a_whole_file_gives_every_method_and_no_diff_piece() {
    let pieces = cutting().cut(&[file((1..=9).collect(), true)]);
    assert_eq!(
        of_scope(&pieces, Scope::Method),
        [("Total".to_owned(), 3, 5), ("Refund".to_owned(), 7, 9)]
    );
    assert_eq!(of_scope(&pieces, Scope::Diff), []);
}
