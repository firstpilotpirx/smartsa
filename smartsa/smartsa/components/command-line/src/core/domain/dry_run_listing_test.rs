use super::{DryRunListing, ListedPair, ListedPairing, ListingCounts};
use crate::core::domain::pair::Pair;
use crate::core::domain::pairing::{NoPair, Pairing};
use crate::core::domain::piece::{Piece, PieceFacts};
use crate::core::domain::scope::Scope;

fn piece(path: &str, scope: Scope, name: &str, lines: (u32, u32)) -> Piece {
    Piece {
        path: path.into(),
        language: "go".into(),
        scope,
        name: name.into(),
        text: String::new(),
        first_line: lines.0,
        last_line: lines.1,
        changed_lines: vec![lines.0],
        facts: PieceFacts::default(),
        before: None,
        message: None,
        short: None,
    }
}

fn pair(piece: usize, rule: &str, votes: u32) -> Pair {
    Pair {
        piece,
        rule_id: rule.into(),
        rule_name: format!("rule {rule}"),
        votes,
        pairing: None,
        short: false,
    }
}

fn two_file_pair(piece: usize, pairing: Pairing) -> Pair {
    Pair {
        pairing: Some(pairing),
        ..pair(piece, "T17", 1)
    }
}

fn rows(listing: &DryRunListing) -> Vec<(String, String, Scope, String, String)> {
    listing
        .files
        .iter()
        .flat_map(|file| {
            file.pairs.iter().map(|p| {
                (
                    file.path.clone(),
                    p.range.clone(),
                    p.scope,
                    p.name.clone(),
                    p.rule_id.clone(),
                )
            })
        })
        .collect()
}

#[test]
fn files_come_in_path_order() {
    let pieces = [
        piece("web/cart.ts", Scope::Method, "addItem", (1, 9)),
        piece("src/a.go", Scope::Method, "Total", (1, 9)),
    ];
    let listing = DryRunListing::new("x".into(), &pieces, &[pair(0, "N01", 1), pair(1, "N01", 1)]);
    let paths: Vec<&str> = listing.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["src/a.go", "web/cart.ts"]);
}

#[test]
fn pieces_come_by_first_line_then_scope_then_rule_order() {
    let pieces = [
        piece("a.go", Scope::File, "a.go", (1, 40)),
        piece("a.go", Scope::Method, "Late", (20, 30)),
        piece("a.go", Scope::Class, "Shop", (3, 18)),
        piece("a.go", Scope::Method, "Total", (3, 10)),
        piece("a.go", Scope::Diff, "Total", (3, 3)),
    ];
    let pairs = [
        pair(0, "F01", 1),
        pair(1, "N01", 1),
        pair(2, "C01", 1),
        pair(3, "N01", 1),
        pair(3, "D01", 1),
        pair(4, "L01", 1),
    ];
    let listing = DryRunListing::new("x".into(), &pieces, &pairs);
    let order: Vec<(Scope, String, String)> = rows(&listing)
        .into_iter()
        .map(|(_, _, scope, name, rule)| (scope, name, rule))
        .collect();
    assert_eq!(
        order,
        [
            (Scope::File, "a.go".to_owned(), "F01".to_owned()),
            (Scope::Diff, "Total".to_owned(), "L01".to_owned()),
            (Scope::Method, "Total".to_owned(), "N01".to_owned()),
            (Scope::Method, "Total".to_owned(), "D01".to_owned()),
            (Scope::Class, "Shop".to_owned(), "C01".to_owned()),
            (Scope::Method, "Late".to_owned(), "N01".to_owned()),
        ]
    );
}

#[test]
fn a_range_shows_first_and_last_line_and_a_one_line_piece_one_number() {
    let pieces = [
        piece("a.go", Scope::Method, "Total", (12, 30)),
        piece("a.go", Scope::Diff, "Total", (40, 40)),
    ];
    let listing = DryRunListing::new("x".into(), &pieces, &[pair(0, "N01", 1), pair(1, "L01", 1)]);
    let ranges: Vec<String> = rows(&listing).into_iter().map(|row| row.1).collect();
    assert_eq!(ranges, ["12-30", "40"]);
}

#[test]
fn the_pair_line_keeps_the_rule_name() {
    let pieces = [piece("a.go", Scope::Method, "Total", (12, 30))];
    let listing = DryRunListing::new("x".into(), &pieces, &[pair(0, "N01", 1)]);
    assert_eq!(
        listing.files[0].pairs,
        [ListedPair {
            range: "12-30".into(),
            scope: Scope::Method,
            name: "Total".into(),
            rule_id: "N01".into(),
            rule_name: "rule N01".into(),
            pairing: None,
            short: false,
        }]
    );
}

#[test]
fn the_pair_line_follows_the_pair() {
    let pieces = [piece(
        "billing/invoice_test.go",
        Scope::Method,
        "TestTotalAddsTax",
        (12, 16),
    )];
    let tested = piece("billing/invoice.go", Scope::Method, "Total", (22, 30));
    let listing = DryRunListing::new(
        "x".into(),
        &pieces,
        &[two_file_pair(0, Pairing::Found(Box::new(tested)))],
    );
    assert_eq!(
        listing.files[0].pairs[0].pairing,
        Some(ListedPairing::Pair {
            path: "billing/invoice.go".into(),
            range: "22-30".into(),
            name: "Total".into(),
        })
    );
    assert_eq!(listing.counts.pairs, 1);
    assert_eq!(listing.counts.model_calls, 1);
}

#[test]
fn a_pair_with_no_pair_piece_is_marked_and_not_counted() {
    let pieces = [
        piece(
            "billing/invoice_test.go",
            Scope::Method,
            "TestRound",
            (18, 21),
        ),
        piece(
            "report/csv_test.go",
            Scope::Method,
            "TestWriteHeader",
            (5, 9),
        ),
    ];
    let listing = DryRunListing::new(
        "x".into(),
        &pieces,
        &[
            two_file_pair(0, Pairing::Missing(NoPair::NoTestedMethod)),
            two_file_pair(1, Pairing::Missing(NoPair::NoPairFile)),
        ],
    );
    let marks: Vec<Option<ListedPairing>> = listing
        .files
        .iter()
        .flat_map(|file| file.pairs.iter().map(|p| p.pairing.clone()))
        .collect();
    assert_eq!(
        marks,
        [
            Some(ListedPairing::Missing(NoPair::NoTestedMethod)),
            Some(ListedPairing::Missing(NoPair::NoPairFile)),
        ]
    );
    assert_eq!(
        listing.counts.pairs, 0,
        "a pair with no pair piece is no pair"
    );
    assert_eq!(listing.counts.model_calls, 0, "and costs no model call");
    assert_eq!(listing.counts.pieces, 2);
}

#[test]
fn counts_add_votes_and_count_every_piece_and_file_that_gave_one() {
    let pieces = [
        piece("a.go", Scope::Method, "Total", (12, 30)),
        piece("a.go", Scope::File, "a.go", (1, 40)),
        piece("b.go", Scope::File, "b.go", (1, 9)),
    ];
    let listing = DryRunListing::new(
        "the last commit".into(),
        &pieces,
        &[pair(0, "N01", 1), pair(0, "D01", 3)],
    );
    assert_eq!(listing.mode, "the last commit");
    assert_eq!(
        listing.counts,
        ListingCounts {
            pairs: 2,
            model_calls: 4,
            pieces: 3,
            files: 2,
        }
    );
    let paths: Vec<&str> = listing.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["a.go"], "a file with no pair is not listed");
}

#[test]
fn nothing_changed_counts_zero() {
    let listing = DryRunListing::new("uncommitted changes".into(), &[], &[]);
    assert_eq!(listing.files, []);
    assert_eq!(listing.counts, ListingCounts::default());
}

#[test]
fn a_package_piece_is_listed_under_its_folder_path_before_its_files() {
    let pieces = [
        piece("src/billing/Invoice.java", Scope::Method, "total", (5, 9)),
        piece("src/billing/", Scope::Package, "billing", (1, 3)),
    ];
    let listing = DryRunListing::new("x".into(), &pieces, &[pair(0, "M01", 1), pair(1, "N04", 1)]);
    let paths: Vec<&str> = listing.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, ["src/billing/", "src/billing/Invoice.java"]);
}

#[test]
fn a_folder_path_is_not_counted_as_a_file() {
    let pieces = [
        piece("src/billing/Invoice.java", Scope::Method, "total", (5, 9)),
        piece("src/billing/", Scope::Package, "billing", (1, 3)),
    ];
    let listing = DryRunListing::new("x".into(), &pieces, &[pair(1, "N04", 1)]);
    assert_eq!(listing.counts.pieces, 2);
    assert_eq!(
        listing.counts.files, 1,
        "the folder of a package piece is no file"
    );
}

#[test]
fn a_short_form_pair_is_listed_as_short() {
    let pieces = [piece("src/Ledger.java", Scope::Class, "Ledger", (1, 300))];
    let short = Pair {
        short: true,
        ..pair(0, "N03", 1)
    };
    let listing = DryRunListing::new("x".into(), &pieces, &[short, pair(0, "C01", 1)]);
    let flags: Vec<bool> = listing.files[0].pairs.iter().map(|p| p.short).collect();
    assert_eq!(flags, [true, false]);
}
