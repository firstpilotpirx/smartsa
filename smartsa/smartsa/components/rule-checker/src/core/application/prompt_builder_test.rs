use super::PromptBuilder;
use crate::core::domain::check_pair::CheckPair;
use crate::core::domain::example::{Example, Verdict};
use crate::core::domain::piece_input::PieceInput;
use crate::core::domain::rule_input::RuleInput;
use crate::core::domain::severity::Severity;

const FULL_TEMPLATE: &str = "Rule: {name}\nQuestion: {question}\nViolation if:\n{violation_if}\nNot a violation:\n{not_violation}\nExamples:\n{examples}\nLanguage: {language}\nCode:\n{code}\n";

fn java_method() -> PieceInput {
    PieceInput {
        path: "src/Login.java".to_owned(),
        language: "java".to_owned(),
        package: "com.acme".to_owned(),
        class: "Login".to_owned(),
        function: "isValid".to_owned(),
        signature: "boolean isValid()".to_owned(),
        scope: "method".to_owned(),
        place: "com.acme.Login.isValid".to_owned(),
        text: "boolean isValid() {\n    count = 0;\n    return true;\n}".to_owned(),
        first_line: 40,
        last_line: 43,
        changed_lines: vec![40, 41, 42, 43],
        before: None,
        before_first_line: 0,
        message: None,
        line_numbers: None,
        before_line_numbers: None,
    }
}

/// The Java method total of the class Order at lines 40-52, lines 42, 43 and
/// 50 changed.
fn order_total() -> PieceInput {
    PieceInput {
        path: "src/Order.java".to_owned(),
        language: "java".to_owned(),
        package: "com.acme.billing".to_owned(),
        class: "Order".to_owned(),
        function: "total".to_owned(),
        signature: "public int total()".to_owned(),
        scope: "method".to_owned(),
        place: "com.acme.billing.Order.total".to_owned(),
        text: (40..=52)
            .map(|n| format!("line {n}"))
            .collect::<Vec<_>>()
            .join("\n"),
        first_line: 40,
        last_line: 52,
        changed_lines: vec![42, 43, 50],
        ..java_method()
    }
}

/// A Java file piece: it has no class, function or signature.
fn java_file() -> PieceInput {
    PieceInput {
        path: "src/Order.java".to_owned(),
        language: "java".to_owned(),
        package: "com.acme.billing".to_owned(),
        class: String::new(),
        function: String::new(),
        signature: String::new(),
        scope: "file".to_owned(),
        place: "com.acme.billing".to_owned(),
        text: "package com.acme.billing;".to_owned(),
        first_line: 1,
        last_line: 1,
        changed_lines: vec![1],
        ..java_method()
    }
}

fn build_for(template: &str, piece: &PieceInput, rule: &RuleInput) -> String {
    PromptBuilder::new(template)
        .build(piece, rule)
        .as_str()
        .to_owned()
}

#[test]
fn piece_facts_are_filled() {
    let prompt = build_for(
        "{path}|{package}|{class}|{function}|{signature}|{scope}|{lines}|{changed_lines}",
        &order_total(),
        &query_rule(),
    );

    assert_eq!(
        prompt,
        "src/Order.java|com.acme.billing|Order|total|public int total()|method|40-52|42-43, 50"
    );
}

#[test]
fn a_missing_fact_is_empty() {
    let prompt = build_for("[{class}][{function}]", &java_file(), &query_rule());

    assert_eq!(prompt, "[][]");
}

#[test]
fn file_lines_and_changed_marks() {
    let piece = PieceInput {
        text: "int a() {\n    return 1;\n}".to_owned(),
        first_line: 9,
        last_line: 11,
        changed_lines: vec![10],
        ..java_method()
    };

    let prompt = build_for("{code}", &piece, &query_rule());

    assert_eq!(prompt, "   9 | int a() {\n> 10 |     return 1;\n  11 | }");
}

#[test]
fn example_lines_are_numbered() {
    let mut rule = query_rule();
    rule.examples = vec![Example {
        verdict: Verdict::Violation,
        code: "void a() {\n    x = 1;\n}".to_owned(),
        quote: Some("x = 1;".to_owned()),
        reason: Some("sets x".to_owned()),
    }];

    let prompt = build_for("{examples}", &java_method(), &rule);

    assert_eq!(
        prompt,
        "Example (violation):\n  1 | void a() {\n  2 |     x = 1;\n  3 | }\nAnswer: {\"reason\": \"sets x\", \"violation\": true, \"line\": 2, \"quote\": \"x = 1;\"}"
    );
}

const PAIR_TEMPLATE: &str = "PIECE 1 ({path}, lines {lines}):\n{code}\nPIECE 2 ({pair_path}, lines {pair_lines}, {pair_function}):\nSignature: {pair_signature}\n{pair_code}";

/// The Go method Total of the source file at lines 22-24, read from the
/// working tree: no changed lines.
fn invoice_total() -> PieceInput {
    PieceInput {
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
    }
}

fn two_file(pair: Option<PieceInput>) -> CheckPair {
    CheckPair {
        piece: PieceInput {
            path: "billing/invoice_test.go".to_owned(),
            text: "func TestTotal(t *testing.T) {\n    inv.Total()\n}".to_owned(),
            first_line: 12,
            last_line: 14,
            changed_lines: vec![13],
            ..java_method()
        },
        rule: query_rule(),
        pair,
    }
}

#[test]
fn both_pieces_are_in_the_prompt() {
    let prompt = PromptBuilder::new("{code}")
        .with_pair_template(PAIR_TEMPLATE)
        .build_pair(&two_file(Some(invoice_total())))
        .as_str()
        .to_owned();

    assert_eq!(
        prompt,
        "PIECE 1 (billing/invoice_test.go, lines 12-14):\n  12 | func TestTotal(t *testing.T) {\n> 13 |     inv.Total()\n  14 | }\nPIECE 2 (billing/invoice.go, lines 22-24, Total):\nSignature: func (i Invoice) Total() float64\n  22 | func (i Invoice) Total() float64 {\n  23 |     return i.Net\n  24 | }"
    );
}

#[test]
fn a_pair_without_a_pair_piece_uses_the_main_template() {
    let prompt = PromptBuilder::new("MAIN {path}")
        .with_pair_template(PAIR_TEMPLATE)
        .build_pair(&two_file(None))
        .as_str()
        .to_owned();

    assert_eq!(prompt, "MAIN billing/invoice_test.go");
}

#[test]
fn pair_placeholders_are_empty_without_a_pair_piece() {
    let prompt = PromptBuilder::new("[{pair_path}][{pair_code}]")
        .build_pair(&two_file(None))
        .as_str()
        .to_owned();

    assert_eq!(prompt, "[][]");
}

fn query_rule() -> RuleInput {
    RuleInput {
        id: "N01".to_owned(),
        name: "Query method with a side effect".to_owned(),
        severity: Severity::Error,
        votes: 1,
        quote_required: true,
        report_unchanged_lines: false,
        question: "Does the method change state?".to_owned(),
        violation_if: vec![
            "it assigns a field".to_owned(),
            "it calls a setter".to_owned(),
        ],
        not_violation: vec!["it only reads".to_owned()],
        examples: vec![
            Example {
                verdict: Verdict::Violation,
                code: "boolean isOpen() {\n    opened = true;\n    return opened;\n}".to_owned(),
                quote: Some("opened = true;".to_owned()),
                reason: Some("the check \"sets\" a field".to_owned()),
            },
            Example {
                verdict: Verdict::Ok,
                code: "boolean isOpen() {\n    return opened;\n}".to_owned(),
                quote: None,
                reason: None,
            },
        ],
    }
}

fn build(template: &str) -> String {
    PromptBuilder::new(template)
        .build(&java_method(), &query_rule())
        .as_str()
        .to_owned()
}

#[test]
fn placeholders_are_filled() {
    let prompt = build(FULL_TEMPLATE);

    assert!(
        prompt.contains("Rule: Query method with a side effect\n"),
        "{prompt}"
    );
    assert!(
        prompt.contains("Question: Does the method change state?\n"),
        "{prompt}"
    );
    assert!(
        prompt.contains("Violation if:\n- it assigns a field\n- it calls a setter\n"),
        "{prompt}"
    );
    assert!(
        prompt.contains("Not a violation:\n- it only reads\n"),
        "{prompt}"
    );
    assert!(
        prompt.contains("Example (violation):\n  1 | boolean isOpen() {\n  2 |     opened = true;\n  3 |     return opened;\n  4 | }\nAnswer: "),
        "{prompt}"
    );
    assert!(
        prompt.contains(
            "Example (ok):\n  1 | boolean isOpen() {\n  2 |     return opened;\n  3 | }\nAnswer: "
        ),
        "{prompt}"
    );
    assert!(prompt.contains("Language: java\n"), "{prompt}");
    assert!(
        prompt.contains("Code:\n> 40 | boolean isValid() {\n> 41 |     count = 0;\n> 42 |     return true;\n> 43 | }\n"),
        "{prompt}"
    );
    assert!(!prompt.contains("{name}"), "{prompt}");
}

#[test]
fn other_braces_stay() {
    let template = "Answer as {\"violation\": true, \"line\": 1}.\nKeep {unknown} and {code}.";

    let prompt = build(template);

    assert!(
        prompt.starts_with(
            "Answer as {\"violation\": true, \"line\": 1}.\nKeep {unknown} and > 40 | boolean isValid() {"
        ),
        "{prompt}"
    );
}

#[test]
fn a_value_holding_a_placeholder_is_not_filled_again() {
    let mut rule = query_rule();
    rule.question = "Is {code} pure?".to_owned();

    let prompt = PromptBuilder::new("{question}|{code}")
        .build(&java_method(), &rule)
        .as_str()
        .to_owned();

    assert!(
        prompt.starts_with("Is {code} pure?|> 40 | boolean isValid()"),
        "{prompt}"
    );
}

#[test]
fn examples_carry_sample_answers() {
    let prompt = build("{examples}");

    assert_eq!(
        prompt,
        "Example (violation):\n  1 | boolean isOpen() {\n  2 |     opened = true;\n  3 |     return opened;\n  4 | }\nAnswer: {\"reason\": \"the check \\\"sets\\\" a field\", \"violation\": true, \"line\": 2, \"quote\": \"opened = true;\"}\n\nExample (ok):\n  1 | boolean isOpen() {\n  2 |     return opened;\n  3 | }\nAnswer: {\"violation\": false}"
    );
}

#[test]
fn the_reason_comes_before_the_verdict() {
    let prompt = build("{examples}");

    let reason = prompt.find("\"reason\"").unwrap();
    let verdict = prompt.find("\"violation\": true").unwrap();
    assert!(reason < verdict, "{prompt}");
}

/// The short form of the Java class Order: its lines 12, 40 and 95, line 40 changed.
fn order_short_form() -> PieceInput {
    PieceInput {
        scope: "class".to_owned(),
        text: "public class Order {\n    private int total;\n    public int sum() {".to_owned(),
        first_line: 12,
        last_line: 95,
        changed_lines: vec![40],
        line_numbers: Some(vec![12, 40, 95]),
        ..java_method()
    }
}

#[test]
fn a_short_form_keeps_its_file_lines() {
    let prompt = build_for("{code}", &order_short_form(), &query_rule());

    assert_eq!(
        prompt,
        "  12 | public class Order {\n> 40 |     private int total;\n  95 |     public int sum() {"
    );
}

#[test]
fn the_code_before_of_a_short_form_keeps_its_old_file_lines() {
    let piece = PieceInput {
        before: Some("public class Order {\n    private int sum;".to_owned()),
        before_first_line: 5,
        before_line_numbers: Some(vec![5, 30]),
        ..order_short_form()
    };

    let prompt = PromptBuilder::new("shared")
        .with_change("{before}")
        .build(&piece, &query_rule())
        .as_str()
        .to_owned();

    assert_eq!(
        prompt,
        "   5 | public class Order {\n  30 |     private int sum;"
    );
}

#[test]
fn a_class_change_piece_uses_the_change_template() {
    let piece = PieceInput {
        scope: "class_change".to_owned(),
        before: Some("public class Order {\n}".to_owned()),
        before_first_line: 12,
        ..java_method()
    };

    let prompt = PromptBuilder::new("shared {code}")
        .with_change("BEFORE\n{before}\nAFTER\n{after}")
        .build(&piece, &query_rule())
        .as_str()
        .to_owned();

    assert!(
        prompt.starts_with("BEFORE\n  12 | public class Order {"),
        "{prompt}"
    );
    assert!(
        prompt.contains("AFTER\n> 40 | boolean isValid() {"),
        "{prompt}"
    );
}
