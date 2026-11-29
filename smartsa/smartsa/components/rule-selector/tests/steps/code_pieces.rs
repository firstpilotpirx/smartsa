//! Steps of the code-pieces capability for the rule selector. Every name of a
//! key or field lives here, never in the `.feature` files.

use cucumber::{given, then, when};
use rule_selector::LineLimitSpec;

use super::world::SelectWorld;

const FOLDER: &str = "src";
const LINES: u32 = 5;
const NO_CALL: &str = "print";
const FILE_SCOPE: &str = "file";
const CHANGE_SCOPE: &str = "change";

// ---- Given: the changed code ----

#[given(expr = "a git repository whose last commit changes a {word} method {string}")]
fn changes_method(world: &mut SelectWorld, lang: String, name: String) {
    world.add_method(&lang, &name, FOLDER, LINES, NO_CALL);
}

#[given(
    expr = "a git repository whose last commit changes a {word} method {string} in the folder {string}"
)]
fn changes_method_in(world: &mut SelectWorld, lang: String, name: String, folder: String) {
    world.add_method(&lang, &name, &folder, LINES, NO_CALL);
}

#[given(
    expr = "a git repository whose last commit changes a {word} method {string} of {int} lines"
)]
fn changes_method_of(world: &mut SelectWorld, lang: String, name: String, lines: u32) {
    world.add_method(&lang, &name, FOLDER, lines, NO_CALL);
}

#[given(
    expr = "a git repository whose last commit changes the {word} methods {string} and {string}"
)]
fn changes_methods(world: &mut SelectWorld, lang: String, first: String, second: String) {
    world.add_method(&lang, &first, FOLDER, LINES, NO_CALL);
    world.add_method(&lang, &second, FOLDER, LINES, NO_CALL);
}

#[given(
    expr = "a git repository whose last commit changes the {word} methods {string} and {string}, where only {string} calls {string}"
)]
fn changes_methods_one_calling(
    world: &mut SelectWorld,
    lang: String,
    first: String,
    second: String,
    caller: String,
    call: String,
) {
    for name in [first, second] {
        let body_call = if name == caller {
            call.as_str()
        } else {
            NO_CALL
        };
        world.add_method(&lang, &name, FOLDER, LINES, body_call);
    }
}

#[given(expr = "a git repository with an uncommitted change to a {word} method {string}")]
fn uncommitted_method(world: &mut SelectWorld, lang: String, name: String) {
    world.add_change(&lang, &name, false);
}

#[given(expr = "a git repository whose last commit changes a {word} file {string}")]
fn changes_file(world: &mut SelectWorld, lang: String, name: String) {
    world.add_file(&lang, &name, LINES);
}

#[given(expr = "a git repository whose last commit changes a {word} file {string} of {int} lines")]
fn changes_file_of(world: &mut SelectWorld, lang: String, name: String, lines: u32) {
    world.add_file(&lang, &name, lines);
}

// ---- Given: the rules ----

#[given(expr = "a file rule {string} for {word}")]
#[given(expr = "a file rule {string} whose only language set is {word}")]
fn file_rule(world: &mut SelectWorld, id: String, lang: String) {
    world.add_rule(&id, &lang, |rule| FILE_SCOPE.clone_into(&mut rule.scope));
}

#[given(expr = "a file rule {string} for {word} with a size limit of {int} to {int} lines")]
fn file_rule_with_limit(world: &mut SelectWorld, id: String, lang: String, min: u32, max: u32) {
    world.add_rule(&id, &lang, |rule| {
        FILE_SCOPE.clone_into(&mut rule.scope);
        rule.lines = Some(LineLimitSpec { min, max });
    });
}

#[given(expr = "a change rule {string} for {word}")]
fn change_rule(world: &mut SelectWorld, id: String, lang: String) {
    world.add_rule(&id, &lang, |rule| CHANGE_SCOPE.clone_into(&mut rule.scope));
}

#[given(expr = "a change rule {string} for {word} that needs a commit message")]
fn change_rule_needing_message(world: &mut SelectWorld, id: String, lang: String) {
    world.add_rule(&id, &lang, |rule| {
        CHANGE_SCOPE.clone_into(&mut rule.scope);
        rule.needs_message = true;
    });
}

#[given(expr = "a method rule {string} for {word}")]
fn method_rule(world: &mut SelectWorld, id: String, lang: String) {
    world.add_rule(&id, &lang, |_| {});
}

#[given(expr = "a method rule {string} whose only language set is {word}")]
fn rule_of_language(world: &mut SelectWorld, id: String, lang: String) {
    world.add_rule(&id, &lang, |_| {});
}

#[given(expr = "a method rule {string} for {word} whose paths hold only the folder {string}")]
fn rule_with_paths(world: &mut SelectWorld, id: String, lang: String, folder: String) {
    world.add_rule(&id, &lang, |rule| {
        rule.language_sets[0].paths = Some(vec![format!("{folder}/**")]);
    });
}

#[given(expr = "a method rule {string} for {word} with a size limit of {int} to {int} lines")]
fn rule_with_limit(world: &mut SelectWorld, id: String, lang: String, min: u32, max: u32) {
    world.add_rule(&id, &lang, |rule| {
        rule.lines = Some(LineLimitSpec { min, max });
    });
}

#[given(
    expr = "a method rule {string} for {word} whose name regex matches names that start with {string}"
)]
fn rule_with_name_regex(world: &mut SelectWorld, id: String, lang: String, prefix: String) {
    world.add_rule(&id, &lang, |rule| {
        rule.language_sets[0].name_regex = Some(format!("^{}", regex_escape(&prefix)));
    });
}

#[given(expr = "a method rule {string} for {word} whose body regex matches {string}")]
fn rule_with_body_regex(world: &mut SelectWorld, id: String, lang: String, call: String) {
    world.add_rule(&id, &lang, |rule| {
        rule.language_sets[0].body_regex = Some(format!(r"\b{}\(", regex_escape(&call)));
    });
}

#[given(
    expr = "a settings file that holds a rule {string} with a name regex that does not compile"
)]
fn rule_with_bad_regex(world: &mut SelectWorld, id: String) {
    world.add_rule(&id, "Go", |rule| {
        rule.language_sets[0].name_regex = Some("^(get".to_owned());
    });
}

/// `text` with every regex meta character escaped; step values are plain words.
fn regex_escape(text: &str) -> String {
    assert!(
        text.chars().all(char::is_alphanumeric),
        "a step value must be a plain word, got {text:?}"
    );
    text.to_owned()
}

// ---- When ----

#[when("the user asks for a dry run of the last commit")]
#[when("the user asks for a dry run of the uncommitted changes")]
#[when("the user asks for a dry run")]
fn dry_run(world: &mut SelectWorld) {
    world.run();
}

// ---- Then ----

#[then(expr = "the output lists no pair with the rule {string}")]
fn no_pair_with(world: &mut SelectWorld, id: String) {
    let pairs = world.pairs();
    assert!(
        pairs.iter().all(|(_, rule)| *rule != id),
        "pairs with {id}: {pairs:?}"
    );
}

#[then(expr = "the output pairs the method {string} with the rule {string}")]
#[then(expr = "the output pairs the file {string} with the rule {string}")]
fn pairs_method_with(world: &mut SelectWorld, name: String, id: String) {
    let pairs = world.pairs();
    assert!(
        pairs.contains(&(name.clone(), id.clone())),
        "no {name} + {id} in {pairs:?}"
    );
}

#[then(expr = "the output pairs the method {string} with the rule {string} only")]
fn pairs_method_with_only(world: &mut SelectWorld, name: String, id: String) {
    let rules: Vec<String> = world
        .pairs()
        .into_iter()
        .filter(|(method, _)| *method == name)
        .map(|(_, rule)| rule)
        .collect();
    assert_eq!(rules, [id], "the rules paired with {name}");
}

#[then(expr = "the output pairs the rule {string} with {string} only")]
fn pairs_rule_with_only(world: &mut SelectWorld, id: String, name: String) {
    let methods: Vec<String> = world
        .pairs()
        .into_iter()
        .filter(|(_, rule)| *rule == id)
        .map(|(method, _)| method)
        .collect();
    assert_eq!(methods, [name], "the methods paired with {id}");
}

#[then("the dry run fails")]
fn dry_run_fails(world: &mut SelectWorld) {
    world.error();
}

#[then(expr = "the error names the rule {string} and its name regex key")]
fn error_names_rule_and_key(world: &mut SelectWorld, id: String) {
    let text = world.error().text();
    assert!(text.contains(&format!("rule {id}")), "{text}");
    let key = format!("rules.{id}.language_sets[0].name_regex");
    assert!(text.contains(&key), "{text}");
}

#[then("the error has a hint line")]
fn error_has_hint(world: &mut SelectWorld) {
    let hint = world.error().hint();
    assert!(!hint.is_empty() && !hint.contains('\n'), "{hint:?}");
}
