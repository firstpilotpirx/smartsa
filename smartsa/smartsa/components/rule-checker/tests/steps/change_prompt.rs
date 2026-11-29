//! Steps of the change prompt: the change template, its placeholders and
//! the quote taken from the code after the change.

use cucumber::{given, then, when};
use rule_checker::core::domain::piece_input::PieceInput;

use super::fakes::Reply;
use super::world::{CHANGE_TEMPLATE, CheckWorld, TEMPLATE};

const MESSAGE: &str = "fix: add the two amounts";

/// A Go method at lines 12-14 whose line 13 now adds; before the change it
/// sat at lines 10-12 and subtracted.
fn go_change_piece() -> PieceInput {
    PieceInput {
        path: "billing/total.go".to_owned(),
        language: "go".to_owned(),
        package: "billing".to_owned(),
        class: String::new(),
        function: "Total".to_owned(),
        signature: "func Total(a, b int) int".to_owned(),
        scope: "change".to_owned(),
        place: "billing.Total".to_owned(),
        text: "func Total(a, b int) int {\n\treturn a + b\n}".to_owned(),
        first_line: 12,
        last_line: 14,
        changed_lines: vec![13],
        before: Some("func Total(a, b int) int {\n\treturn a - b\n}".to_owned()),
        before_first_line: 10,
        message: Some(MESSAGE.to_owned()),
        line_numbers: None,
        before_line_numbers: None,
    }
}

#[given("a change template that names the code before, the code after and the commit message")]
fn change_template(world: &mut CheckWorld) {
    CHANGE_TEMPLATE.clone_into(&mut world.settings.change_template);
    TEMPLATE.clone_into(&mut world.settings.template);
}

#[given("a change template and a shared template with different texts")]
fn two_templates(world: &mut CheckWorld) {
    change_template(world);
}

#[given(
    regex = r"^a change piece (?:of a Go method with a commit message|whose removed line is not in the code after the change)$"
)]
fn change_piece(world: &mut CheckWorld) {
    world.pairs[0].piece = go_change_piece();
}

#[given("a rule that requires a quote and a model that quotes that removed line")]
fn model_quotes_removed_line(world: &mut CheckWorld) {
    world.pairs[0].rule.quote_required = true;
    world.model.default = Reply::Violation;
    world.model.quote = Some("return a - b".to_owned());
}

#[when("the piece is checked against a change rule")]
async fn checked_against_change_rule(world: &mut CheckWorld) {
    "X01".clone_into(&mut world.pairs[0].rule.id);
    world.check().await;
}

#[when("a method piece is checked against a method rule")]
async fn method_piece_checked(world: &mut CheckWorld) {
    world.check().await;
}

#[then(
    "the model receives the method's code before the change, its code after it and the commit message"
)]
fn receives_before_after_message(world: &mut CheckWorld) {
    let prompt = world.model.last_prompt();
    let expected = format!(
        "Change rule: Query method with a side effect\nMessage:\n{MESSAGE}\n\
         Before:\n  10 | func Total(a, b int) int {{\n  11 | \treturn a - b\n  12 | }}\n\
         After:\n  12 | func Total(a, b int) int {{\n> 13 | \treturn a + b\n  14 | }}\n"
    );
    assert_eq!(prompt, expected);
}

#[then("it does not receive the text of the shared prompt template")]
fn no_shared_template(world: &mut CheckWorld) {
    let prompt = world.model.last_prompt();
    assert!(!prompt.contains("Question:"), "prompt: {prompt}");
}

#[then("the model receives the text of the shared template")]
fn receives_shared_template(world: &mut CheckWorld) {
    let prompt = world.model.last_prompt();
    assert!(prompt.starts_with("Rule: "), "prompt: {prompt}");
    assert!(prompt.contains("Question: "), "prompt: {prompt}");
    assert!(!prompt.contains("Change rule:"), "prompt: {prompt}");
}
