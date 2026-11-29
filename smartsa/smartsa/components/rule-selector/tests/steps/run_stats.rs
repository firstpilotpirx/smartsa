//! Steps of the run-stats capability for the rule selector: the detector
//! result of each applying piece and rule. Every name of a key or field lives
//! here, never in the `.feature` files.

use cucumber::{given, then, when};

use super::world::SelectWorld;

const FOLDER: &str = "src";
const LINES: u32 = 5;
const METHOD: &str = "Init";

// ---- Given ----

#[given(expr = "a git repository whose last commit changes a {word} method that holds {word}")]
fn changes_method_holding(world: &mut SelectWorld, lang: String, call: String) {
    world.add_method(&lang, METHOD, FOLDER, LINES, &call);
}

#[given(expr = "a method rule {string} for {word} whose skip regex matches {word}")]
fn rule_with_skip_regex(world: &mut SelectWorld, id: String, lang: String, text: String) {
    world.add_rule(&id, &lang, |rule| {
        rule.language_sets[0].skip_if_regex = Some(regex_escape(&text));
    });
}

/// `text` with the regex meta characters a step value may hold escaped.
fn regex_escape(text: &str) -> String {
    text.replace('.', r"\.")
}

// ---- When ----

#[when("smartsa checks the last commit")]
fn check_run(world: &mut SelectWorld) {
    world.explain();
}

// ---- Then ----

#[then(expr = "the record of that method and the rule {string} holds the result {word}")]
fn record_holds_result(world: &mut SelectWorld, id: String, result: String) {
    let decisions = world.decisions();
    assert!(
        decisions.contains(&(METHOD.to_owned(), id.clone(), result.clone())),
        "no {METHOD} + {id} = {result} in {decisions:?}"
    );
}
