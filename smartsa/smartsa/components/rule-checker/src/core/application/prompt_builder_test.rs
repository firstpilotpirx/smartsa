use super::PromptBuilder;
use crate::core::domain::example::{Example, Verdict};
use crate::core::domain::piece_input::PieceInput;
use crate::core::domain::rule_input::RuleInput;
use crate::core::domain::severity::Severity;

const FULL_TEMPLATE: &str = "Rule: {name}\nQuestion: {question}\nViolation if:\n{violation_if}\nNot a violation:\n{not_violation}\nExamples:\n{examples}\nLanguage: {language}\nCode:\n{code}\n";

fn java_method() -> PieceInput {
    PieceInput {
        path: "src/Login.java".to_owned(),
        language: "java".to_owned(),
        text: "boolean isValid() {\n    count = 0;\n    return true;\n}".to_owned(),
        first_line: 40,
        changed_lines: vec![40, 41, 42, 43],
    }
}

fn query_rule() -> RuleInput {
    RuleInput {
        id: "N01".to_owned(),
        name: "Query method with a side effect".to_owned(),
        severity: Severity::Error,
        votes: 1,
        quote_required: true,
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
        prompt.contains("Example (violation):\nboolean isOpen() {\n    opened = true;\n    return opened;\n}\nAnswer: "),
        "{prompt}"
    );
    assert!(
        prompt.contains("Example (ok):\nboolean isOpen() {\n    return opened;\n}\nAnswer: "),
        "{prompt}"
    );
    assert!(prompt.contains("Language: java\n"), "{prompt}");
    assert!(
        prompt.contains("Code:\nboolean isValid() {\n    count = 0;\n    return true;\n}\n"),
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
            "Answer as {\"violation\": true, \"line\": 1}.\nKeep {unknown} and boolean isValid() {"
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
        prompt.starts_with("Is {code} pure?|boolean isValid()"),
        "{prompt}"
    );
}

#[test]
fn examples_carry_sample_answers() {
    let prompt = build("{examples}");

    assert_eq!(
        prompt,
        "Example (violation):\nboolean isOpen() {\n    opened = true;\n    return opened;\n}\nAnswer: {\"violation\": true, \"line\": 2, \"quote\": \"opened = true;\", \"reason\": \"the check \\\"sets\\\" a field\"}\n\nExample (ok):\nboolean isOpen() {\n    return opened;\n}\nAnswer: {\"violation\": false}"
    );
}
