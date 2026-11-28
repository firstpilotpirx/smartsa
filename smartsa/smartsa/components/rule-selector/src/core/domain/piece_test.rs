use super::Piece;
use crate::core::domain::test_fixtures::method_piece;

#[test]
fn a_one_line_piece_counts_one_line() {
    let piece = method_piece("a.go", "go", "Run", "func Run() {}");
    assert_eq!(piece.line_count(), 1);
}

#[test]
fn both_ends_count() {
    let piece = Piece {
        first_line: 4,
        last_line: 6,
        ..method_piece("a.go", "go", "Run", "x")
    };
    assert_eq!(piece.line_count(), 3);
}
