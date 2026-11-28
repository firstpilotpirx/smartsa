use regex::Regex;

use super::CompiledSet;
use crate::core::domain::pattern::compile_globs;
use crate::core::domain::test_fixtures::{method_piece, open_set};

const BODY: &str = "@Cacheable\nUser getUser(int id) {\n  return fetch(id);\n}";

fn regex(text: &str) -> Regex {
    Regex::new(text).unwrap()
}

#[test]
fn a_set_holds_its_languages_only() {
    let set = open_set(&["java", "typescript"]);
    assert!(set.holds_language("java"));
    assert!(set.holds_language("typescript"));
    assert!(!set.holds_language("go"));
}

#[test]
fn an_open_set_matches_any_piece() {
    let piece = method_piece("src/A.java", "java", "getUser", BODY);
    assert!(open_set(&["java"]).matches(&piece));
}

#[test]
fn the_paths_must_find_the_file() {
    let set = CompiledSet {
        paths: Some(compile_globs(&["internal/**".to_owned()], "N01", "k").unwrap()),
        ..open_set(&["java"])
    };
    assert!(set.matches(&method_piece("internal/A.java", "java", "getUser", BODY)));
    assert!(!set.matches(&method_piece("cmd/A.java", "java", "getUser", BODY)));
}

#[test]
fn the_name_regex_must_find_the_name() {
    let set = CompiledSet {
        name: Some(regex("^get")),
        ..open_set(&["java"])
    };
    assert!(set.matches(&method_piece("A.java", "java", "getUser", BODY)));
    assert!(!set.matches(&method_piece("A.java", "java", "saveUser", BODY)));
}

#[test]
fn the_body_regex_must_find_the_text() {
    let set = CompiledSet {
        body: Some(regex(r"fetch\(")),
        ..open_set(&["java"])
    };
    assert!(set.matches(&method_piece("A.java", "java", "getUser", BODY)));
    assert!(!set.matches(&method_piece("A.java", "java", "getUser", "int a() {}")));
}

#[test]
fn the_skip_regex_must_not_find_the_text() {
    let set = CompiledSet {
        skip: Some(regex("@Cacheable")),
        ..open_set(&["java"])
    };
    assert!(!set.matches(&method_piece("A.java", "java", "getUser", BODY)));
    assert!(set.matches(&method_piece("A.java", "java", "getUser", "int a() {}")));
}
