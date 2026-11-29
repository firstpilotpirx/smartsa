use super::dry_run_text;
use crate::core::domain::dry_run_listing::{
    DryRunListing, ListedFile, ListedPair, ListedPairing, ListingCounts,
};
use crate::core::domain::pairing::NoPair;
use crate::core::domain::scope::Scope;

fn pair(range: &str, scope: Scope, name: &str, rule_id: &str, rule_name: &str) -> ListedPair {
    ListedPair {
        range: range.to_owned(),
        scope,
        name: name.to_owned(),
        rule_id: rule_id.to_owned(),
        rule_name: rule_name.to_owned(),
        pairing: None,
        short: false,
    }
}

/// The mock's listing of one two-file pair with its pair and two with none.
fn two_file_listing() -> DryRunListing {
    let rule = "Test does not check its method's result";
    let with = |range: &str, name: &str, pairing: ListedPairing| ListedPair {
        pairing: Some(pairing),
        ..pair(range, Scope::Method, name, "T17", rule)
    };
    DryRunListing {
        mode: "every file".to_owned(),
        files: vec![
            ListedFile {
                path: "billing/invoice_test.go".to_owned(),
                pairs: vec![
                    with(
                        "12-16",
                        "TestTotalAddsTax",
                        ListedPairing::Pair {
                            path: "billing/invoice.go".to_owned(),
                            range: "22-30".to_owned(),
                            name: "Total".to_owned(),
                        },
                    ),
                    with(
                        "18-21",
                        "TestRound",
                        ListedPairing::Missing(NoPair::NoTestedMethod),
                    ),
                ],
            },
            ListedFile {
                path: "report/csv_test.go".to_owned(),
                pairs: vec![with(
                    "5-9",
                    "TestWriteHeader",
                    ListedPairing::Missing(NoPair::NoPairFile),
                )],
            },
        ],
        counts: ListingCounts {
            pairs: 1,
            model_calls: 1,
            pieces: 9,
            files: 4,
        },
    }
}

#[test]
fn the_pair_line_follows_the_pair() {
    let text = dry_run_text(&two_file_listing(), false);
    let lines: Vec<&str> = text.lines().collect();
    let at = lines
        .iter()
        .position(|line| line.contains("TestTotalAddsTax"))
        .unwrap_or_else(|| panic!("no test line in:\n{text}"));
    assert_eq!(
        lines.get(at + 1).copied(),
        Some("     ↳ pair billing/invoice.go  22-30  Total"),
        "{text}"
    );
}

#[test]
fn a_pair_with_no_pair_piece_ends_with_the_mark() {
    let text = dry_run_text(&two_file_listing(), false);
    let round = text
        .lines()
        .find(|line| line.contains("TestRound"))
        .unwrap_or_else(|| panic!("no TestRound line in:\n{text}"));
    assert!(
        round.ends_with("Test does not check its method's result  (no pair: no tested method)"),
        "{round:?}"
    );
    let header = text
        .lines()
        .find(|line| line.contains("TestWriteHeader"))
        .unwrap_or_else(|| panic!("no TestWriteHeader line in:\n{text}"));
    assert!(header.ends_with("  (no pair: no pair file)"), "{header:?}");
    assert_eq!(
        text.lines().filter(|line| line.contains('↳')).count(),
        1,
        "a pair with no pair piece has no pair line:\n{text}"
    );
}

#[test]
fn the_pair_line_and_the_mark_are_dim_with_colour() {
    let text = dry_run_text(&two_file_listing(), true);
    for part in [
        "\u{1b}[2m↳ pair billing/invoice.go  22-30  Total\u{1b}[0m",
        "\u{1b}[2m  (no pair: no pair file)\u{1b}[0m",
    ] {
        assert!(text.contains(part), "no {part:?} in {text:?}");
    }
}

#[test]
fn the_listing_pads_columns_across_files_and_counts_in_plural() {
    let listing = DryRunListing {
        mode: "the last commit".to_owned(),
        files: vec![
            ListedFile {
                path: "src/billing/invoice.go".to_owned(),
                pairs: vec![pair("12-30", Scope::Method, "TotalFor", "N01", "Query")],
            },
            ListedFile {
                path: "web/cart.ts".to_owned(),
                pairs: vec![pair("40", Scope::Diff, "addItem", "L01", "Log message")],
            },
        ],
        counts: ListingCounts {
            pairs: 2,
            model_calls: 4,
            pieces: 9,
            files: 2,
        },
    };
    let expected = "dry run: the last commit\n\
                    \n\
                    src/billing/invoice.go\n   \
                    12-30  method  TotalFor  N01  Query\n\
                    web/cart.ts\n      \
                    40  diff    addItem   L01  Log message\n\
                    \n\
                    2 pairs · 4 model calls · 9 pieces · 2 files\n";
    assert_eq!(dry_run_text(&listing, false), expected);
}

#[test]
fn an_empty_listing_is_the_header_and_the_summary_in_plural() {
    let listing = DryRunListing {
        mode: "uncommitted changes".to_owned(),
        files: Vec::new(),
        counts: ListingCounts::default(),
    };
    assert_eq!(
        dry_run_text(&listing, false),
        "dry run: uncommitted changes\n\n0 pairs · 0 model calls · 0 pieces · 0 files\n"
    );
}

fn one_pair_listing() -> DryRunListing {
    DryRunListing {
        mode: "the last commit".to_owned(),
        files: vec![ListedFile {
            path: "src/billing/invoice.go".to_owned(),
            pairs: vec![pair("12-30", Scope::Method, "TotalFor", "N01", "Query")],
        }],
        counts: ListingCounts {
            pairs: 1,
            model_calls: 3,
            pieces: 2,
            files: 1,
        },
    }
}

#[test]
fn without_colour_the_listing_holds_no_escape_codes() {
    assert!(!dry_run_text(&one_pair_listing(), false).contains('\u{1b}'));
}

#[test]
fn with_colour_each_part_has_the_mock_colour() {
    let text = dry_run_text(&one_pair_listing(), true);
    let expected = [
        "\u{1b}[35;1mdry run: the last commit\u{1b}[0m",
        "\u{1b}[36;1msrc/billing/invoice.go\u{1b}[0m",
        "\u{1b}[2m12-30\u{1b}[0m",
        "\u{1b}[2mmethod\u{1b}[0m",
        "\u{1b}[1mTotalFor\u{1b}[0m",
        "\u{1b}[35mN01\u{1b}[0m  Query\n",
        "\u{1b}[1m3\u{1b}[0m\u{1b}[2m model calls\u{1b}[0m",
        "\u{1b}[2m · \u{1b}[0m",
    ];
    for part in expected {
        assert!(text.contains(part), "no {part:?} in {text:?}");
    }
}

#[test]
fn colour_keeps_the_plain_text_and_padding() {
    let coloured = dry_run_text(&one_pair_listing(), true);
    let mut plain = String::new();
    let mut in_escape = false;
    for c in coloured.chars() {
        match c {
            '\u{1b}' => in_escape = true,
            'm' if in_escape => in_escape = false,
            _ if in_escape => {}
            _ => plain.push(c),
        }
    }
    assert_eq!(plain, dry_run_text(&one_pair_listing(), false));
}

#[test]
fn a_count_of_one_is_singular() {
    let listing = DryRunListing {
        mode: "every file".to_owned(),
        files: Vec::new(),
        counts: ListingCounts {
            pairs: 1,
            model_calls: 1,
            pieces: 1,
            files: 1,
        },
    };
    assert!(dry_run_text(&listing, false).ends_with("1 pair · 1 model call · 1 piece · 1 file\n"));
}

fn short_form_listing() -> DryRunListing {
    DryRunListing {
        mode: "the last commit".to_owned(),
        files: vec![
            ListedFile {
                path: "src/main/java/com/acme/billing/".to_owned(),
                pairs: vec![pair(
                    "1-6",
                    Scope::Package,
                    "com.acme.billing",
                    "N04",
                    "Package name says what it holds",
                )],
            },
            ListedFile {
                path: "src/main/java/com/acme/billing/Ledger.java".to_owned(),
                pairs: vec![ListedPair {
                    short: true,
                    ..pair(
                        "1-300",
                        Scope::Class,
                        "Ledger",
                        "N03",
                        "Class name says what it does",
                    )
                }],
            },
        ],
        counts: ListingCounts {
            pairs: 2,
            model_calls: 2,
            pieces: 6,
            files: 1,
        },
    }
}

#[test]
fn a_short_form_pair_ends_with_the_short_form_mark() {
    let text = dry_run_text(&short_form_listing(), false);
    let line = text
        .lines()
        .find(|line| line.contains("N03"))
        .unwrap_or_else(|| panic!("no Ledger line in:\n{text}"));
    assert!(
        line.ends_with("Class name says what it does  (short form)"),
        "{line:?}"
    );
    let package = text
        .lines()
        .find(|line| line.contains("N04"))
        .unwrap_or_else(|| panic!("no package line in:\n{text}"));
    assert!(!package.contains("(short form)"), "{package:?}");
}

#[test]
fn the_short_form_mark_is_dim_with_colour() {
    let text = dry_run_text(&short_form_listing(), true);
    let part = "\u{1b}[2m  (short form)\u{1b}[0m";
    assert!(text.contains(part), "no {part:?} in {text:?}");
}

#[test]
fn a_package_piece_is_listed_under_its_folder_path() {
    let text = dry_run_text(&short_form_listing(), false);
    let lines: Vec<&str> = text.lines().collect();
    let at = lines
        .iter()
        .position(|line| *line == "src/main/java/com/acme/billing/")
        .unwrap_or_else(|| panic!("no folder line in:\n{text}"));
    let words: Vec<&str> = lines[at + 1].split_whitespace().collect();
    assert_eq!(
        words.get(..4),
        Some(&["1-6", "package", "com.acme.billing", "N04"][..]),
        "{text}"
    );
}
