use super::{ExampleView, RulePromptView, RuleView};
use crate::core::domain::example::Example;
use crate::core::domain::severity::Severity;
use crate::core::domain::test_fixtures::rule;
use crate::core::domain::verdict::Verdict;

#[test]
fn a_rule_view_carries_the_severity_the_quote_flag_and_the_prompt() {
    let mut source = rule("N01");
    source.severity = Severity::Warning;
    let view = RuleView::from(&source);
    assert_eq!(view.severity, "warning");
    assert!(view.quote_required);
    assert!(!view.needs_message);
    assert_eq!(
        view.prompt,
        RulePromptView {
            question: "Does the code do the thing?".into(),
            violation_if: vec!["it does".into()],
            not_violation: vec!["it does not".into()],
        }
    );
}

#[test]
fn a_language_set_view_carries_its_examples() {
    let mut source = rule("N01");
    source.language_sets[0].examples = vec![
        Example {
            verdict: Verdict::Violation,
            code: "void a() { x = 1; }".into(),
            quote: Some("x = 1;".into()),
            reason: Some("it writes".into()),
        },
        Example {
            verdict: Verdict::Ok,
            code: "int b() { return x; }".into(),
            quote: None,
            reason: None,
        },
    ];
    let view = RuleView::from(&source);
    assert_eq!(
        view.language_sets[0].examples,
        vec![
            ExampleView {
                verdict: "violation".into(),
                code: "void a() { x = 1; }".into(),
                quote: Some("x = 1;".into()),
                reason: Some("it writes".into()),
            },
            ExampleView {
                verdict: "ok".into(),
                code: "int b() { return x; }".into(),
                quote: None,
                reason: None,
            },
        ]
    );
}
