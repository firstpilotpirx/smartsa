use super::verify;
use crate::core::domain::answer::Answer;
use crate::core::domain::check_pair::CheckPair;
use crate::core::domain::finding::PairPlace;
use crate::core::domain::piece_input::PieceInput;
use crate::core::domain::rule_input::RuleInput;
use crate::core::domain::severity::Severity;

/// File lines 40 to 46.
const METHOD: &str = "boolean isValid() {\n    if (ready) {\n        count = 0;\n    }\n    count = 0;\n    return true;\n}";

fn pair(quote_required: bool, changed_lines: Vec<u32>) -> CheckPair {
    CheckPair {
        piece: PieceInput {
            path: "src/Login.java".to_owned(),
            language: "java".to_owned(),
            package: String::new(),
            class: String::new(),
            function: String::new(),
            signature: String::new(),
            scope: "method".to_owned(),
            place: String::new(),
            text: METHOD.to_owned(),
            first_line: 40,
            last_line: 46,
            changed_lines,
            before: None,
            before_first_line: 0,
            message: None,
            line_numbers: None,
            before_line_numbers: None,
        },
        rule: RuleInput {
            id: "N01".to_owned(),
            name: "Query method with a side effect".to_owned(),
            severity: Severity::Error,
            votes: 1,
            quote_required,
            report_unchanged_lines: false,
            question: "Does the method change state?".to_owned(),
            violation_if: vec![],
            not_violation: vec![],
            examples: vec![],
        },
        pair: None,
    }
}

fn all_lines() -> Vec<u32> {
    (40..=46).collect()
}

fn violation(line: Option<u32>, quote: Option<&str>) -> Answer {
    Answer {
        violation: true,
        line,
        quote: quote.map(str::to_owned),
        reason: Some("the check resets the counter".to_owned()),
        piece: None,
    }
}

/// A Go test at lines 12-15 of the test file, its tested method at lines
/// 22-24 of the source file as its pair; the test's lines 13-14 changed.
fn two_file_pair(quote_required: bool) -> CheckPair {
    let mut checked = pair(quote_required, vec![13, 14]);
    checked.piece = PieceInput {
        path: "billing/invoice_test.go".to_owned(),
        language: "go".to_owned(),
        package: "billing".to_owned(),
        class: String::new(),
        function: "TestTotalAddsTax".to_owned(),
        signature: "func TestTotalAddsTax(t *testing.T)".to_owned(),
        scope: "method".to_owned(),
        place: "billing.TestTotalAddsTax".to_owned(),
        text: "func TestTotalAddsTax(t *testing.T) {\n    inv := Invoice{Net: 100}\n    inv.Total()\n}"
            .to_owned(),
        first_line: 12,
        last_line: 15,
        changed_lines: vec![13, 14],
        before: None,
        before_first_line: 0,
        message: None,
        line_numbers: None,
        before_line_numbers: None,
    };
    checked.pair = Some(PieceInput {
        path: "billing/invoice.go".to_owned(),
        language: "go".to_owned(),
        package: "billing".to_owned(),
        class: "Invoice".to_owned(),
        function: "Total".to_owned(),
        signature: "func (i Invoice) Total() float64".to_owned(),
        scope: "method".to_owned(),
        place: "billing.Invoice.Total".to_owned(),
        text: "func (i Invoice) Total() float64 {\n    return i.Net\n}".to_owned(),
        first_line: 22,
        last_line: 24,
        changed_lines: vec![],
        before: None,
        before_first_line: 0,
        message: None,
        line_numbers: None,
        before_line_numbers: None,
    });
    checked
}

fn in_piece(piece: Option<u32>, line: u32, quote: &str) -> Answer {
    Answer {
        piece,
        ..violation(Some(line), Some(quote))
    }
}

fn place(path: &str, line: u32, name: &str) -> PairPlace {
    PairPlace {
        path: path.to_owned(),
        line,
        name: name.to_owned(),
    }
}

#[test]
fn a_quote_from_the_tested_method() {
    let answer = in_piece(Some(2), 23, "return i.Net");

    let finding = verify(&answer, &two_file_pair(true), false);

    let at = finding.map(|f| (f.path, f.line, f.column, f.pair));
    assert_eq!(
        at,
        Some((
            "billing/invoice.go".to_owned(),
            23,
            5,
            Some(place("billing/invoice_test.go", 12, "TestTotalAddsTax"))
        ))
    );
}

#[test]
fn no_piece_field_reads_as_the_test() {
    let answer = in_piece(None, 14, "inv.Total()");

    let finding = verify(&answer, &two_file_pair(true), false);

    let at = finding.map(|f| (f.path, f.line, f.pair));
    assert_eq!(
        at,
        Some((
            "billing/invoice_test.go".to_owned(),
            14,
            Some(place("billing/invoice.go", 22, "Total"))
        ))
    );
}

#[test]
fn a_quote_in_the_other_piece_is_kept() {
    let answer = in_piece(Some(1), 23, "return i.Net");

    let finding = verify(&answer, &two_file_pair(true), false);

    assert_eq!(
        finding.map(|f| (f.path, f.line)),
        Some(("billing/invoice.go".to_owned(), 23))
    );
}

#[test]
fn a_made_up_quote_in_neither_piece_is_dropped() {
    let answer = in_piece(Some(2), 23, "return i.Gross");

    assert_eq!(verify(&answer, &two_file_pair(true), false), None);
}

#[test]
fn the_changed_line_check_skips_a_quote_in_the_tested_method() {
    let answer = in_piece(Some(2), 23, "return i.Net");

    let finding = verify(&answer, &two_file_pair(true), true);

    assert_eq!(finding.map(|f| f.line), Some(23));
}

#[test]
fn the_changed_line_check_holds_for_a_quote_in_the_test() {
    let answer = in_piece(Some(1), 12, "func TestTotalAddsTax");

    assert_eq!(verify(&answer, &two_file_pair(true), true), None);
}

#[test]
fn without_a_required_quote_the_finding_is_at_the_named_piece() {
    let answer = Answer {
        piece: Some(2),
        ..violation(Some(23), None)
    };

    let finding = verify(&answer, &two_file_pair(false), false);

    assert_eq!(
        finding.map(|f| (f.path, f.line)),
        Some(("billing/invoice.go".to_owned(), 23))
    );
}

#[test]
fn the_line_is_the_file_line() {
    let finding = verify(&violation(Some(42), None), &pair(false, all_lines()), false);

    let finding = finding.map(|f| (f.line, f.rule_id, f.path, f.reason));
    assert_eq!(
        finding,
        Some((
            42,
            "N01".to_owned(),
            "src/Login.java".to_owned(),
            "the check resets the counter".to_owned()
        ))
    );
}

#[test]
fn a_line_outside_the_piece_is_the_pieces_first_line() {
    let finding = verify(&violation(Some(3), None), &pair(false, all_lines()), false);

    assert_eq!(finding.map(|f| (f.line, f.column)), Some((40, 1)));
}

#[test]
fn a_line_after_the_piece_is_the_pieces_first_line() {
    let finding = verify(&violation(Some(99), None), &pair(false, all_lines()), false);

    assert_eq!(finding.map(|f| (f.line, f.column)), Some((40, 1)));
}

#[test]
fn a_no_violation_answer_gives_no_finding() {
    let answer = Answer {
        violation: false,
        ..Answer::default()
    };

    assert_eq!(verify(&answer, &pair(false, all_lines()), false), None);
}

#[test]
fn a_made_up_quote_is_dropped() {
    let answer = violation(Some(42), Some("counter.reset();"));

    assert_eq!(verify(&answer, &pair(true, all_lines()), false), None);
}

#[test]
fn a_missing_quote_is_dropped_when_one_is_required() {
    assert_eq!(
        verify(&violation(Some(42), None), &pair(true, all_lines()), false),
        None
    );
}

#[test]
fn the_quote_sets_the_line_and_column() {
    let answer = violation(Some(41), Some("  return true;  "));

    let finding = verify(&answer, &pair(true, all_lines()), false);

    let at = finding.map(|f| (f.line, f.column, f.quote));
    assert_eq!(at, Some((45, 5, "return true;".to_owned())));
}

#[test]
fn the_models_file_line_wins_when_several_lines_hold_the_quote() {
    let answer = violation(Some(44), Some("count = 0;"));

    let finding = verify(&answer, &pair(true, all_lines()), false);

    assert_eq!(finding.map(|f| (f.line, f.column)), Some((44, 5)));
}

#[test]
fn the_first_line_holding_the_quote_is_taken_when_the_model_names_another() {
    let answer = violation(Some(40), Some("count = 0;"));

    let finding = verify(&answer, &pair(true, all_lines()), false);

    assert_eq!(finding.map(|f| (f.line, f.column)), Some((42, 9)));
}

#[test]
fn a_quote_over_several_lines_is_at_the_line_where_it_starts() {
    let answer = violation(None, Some("count = 0;\n    return true;"));

    let finding = verify(&answer, &pair(true, all_lines()), false);

    assert_eq!(finding.map(|f| (f.line, f.column)), Some((44, 5)));
}

#[test]
fn the_column_counts_chars_on_a_non_ascii_line() {
    let mut checked = pair(true, all_lines());
    checked.piece.text = "void grüße() {\n    \"äöü\"; name = null;\n}".to_owned();
    let answer = violation(Some(41), Some("name = null;"));

    let finding = verify(&answer, &checked, false);

    assert_eq!(finding.map(|f| (f.line, f.column)), Some((41, 12)));
}

#[test]
fn a_copied_number_prefix_with_a_changed_mark_is_stripped() {
    let answer = violation(Some(44), Some("> 44 | count = 0;"));

    let finding = verify(&answer, &pair(true, all_lines()), false);

    let at = finding.map(|f| (f.line, f.column, f.quote));
    assert_eq!(at, Some((44, 5, "count = 0;".to_owned())));
}

#[test]
fn a_copied_number_prefix_without_a_mark_is_stripped() {
    let answer = violation(Some(45), Some("  45 | return true;"));

    let finding = verify(&answer, &pair(true, all_lines()), false);

    let at = finding.map(|f| (f.line, f.column, f.quote));
    assert_eq!(at, Some((45, 5, "return true;".to_owned())));
}

#[test]
fn a_finding_on_an_unchanged_line_is_dropped() {
    let answer = violation(Some(44), Some("count = 0;"));

    assert_eq!(verify(&answer, &pair(true, vec![40, 41]), true), None);
}

#[test]
fn a_finding_on_a_changed_line_is_kept() {
    let answer = violation(Some(44), Some("count = 0;"));

    let finding = verify(&answer, &pair(true, vec![44]), true);

    assert_eq!(finding.map(|f| f.line), Some(44));
}

#[test]
fn a_quote_is_not_checked_when_the_rule_does_not_require_one() {
    let finding = verify(&violation(Some(41), None), &pair(false, all_lines()), false);

    assert_eq!(
        finding.map(|f| (f.line, f.column, f.quote)),
        Some((41, 1, String::new()))
    );
}

#[test]
fn a_missing_line_without_a_required_quote_is_the_first_line() {
    let finding = verify(&violation(None, None), &pair(false, all_lines()), false);

    assert_eq!(finding.map(|f| f.line), Some(40));
}

#[test]
fn a_kept_finding_carries_the_pieces_place() {
    let mut checked = pair(false, all_lines());
    checked.piece.place = "com.acme.Login.isValid".to_owned();

    let finding = verify(&violation(Some(42), None), &checked, false);

    assert_eq!(
        finding.map(|f| f.place),
        Some("com.acme.Login.isValid".to_owned())
    );
}

/// The short form of the Java class Order: its lines 12, 40 and 95.
fn short_form_pair(quote_required: bool) -> CheckPair {
    let mut checked = pair(quote_required, vec![40]);
    checked.piece = PieceInput {
        path: "src/Order.java".to_owned(),
        scope: "class".to_owned(),
        text: "public class Order {\n    private int total;\n    public int sum() {".to_owned(),
        first_line: 12,
        last_line: 95,
        changed_lines: vec![40],
        line_numbers: Some(vec![12, 40, 95]),
        ..checked.piece
    };
    checked
}

#[test]
fn a_quote_in_a_short_form_takes_its_file_line() {
    let answer = violation(Some(40), Some("private int total;"));

    let finding = verify(&answer, &short_form_pair(true), true);

    assert_eq!(finding.map(|f| (f.line, f.column)), Some((40, 5)));
}

#[test]
fn a_line_missing_from_a_short_form_is_its_first_line() {
    let answer = violation(Some(41), None);

    let finding = verify(&answer, &short_form_pair(false), false);

    assert_eq!(finding.map(|f| f.line), Some(12));
}

#[test]
fn a_short_form_line_is_its_file_line_without_a_quote() {
    let answer = violation(Some(95), None);

    let finding = verify(&answer, &short_form_pair(false), false);

    assert_eq!(finding.map(|f| f.line), Some(95));
}

#[test]
fn a_rule_that_reports_unchanged_lines_keeps_the_name_line() {
    let mut checked = pair(true, vec![42]);
    checked.rule.report_unchanged_lines = true;
    let answer = violation(Some(40), Some("boolean isValid() {"));

    let finding = verify(&answer, &checked, true);

    assert_eq!(finding.map(|f| f.line), Some(40));
}

#[test]
fn a_quote_from_the_old_class_code_is_dropped() {
    let mut checked = pair(true, vec![41]);
    checked.piece.scope = "class_change".to_owned();
    checked.piece.before = Some("class Login {\n    removed();\n}".to_owned());
    checked.piece.before_first_line = 40;
    let answer = violation(Some(41), Some("removed();"));

    assert_eq!(verify(&answer, &checked, true), None);
}
