use super::{compile_globs, compile_regex};

const SET_KEY: &str = "rules.N01.language_sets[0]";

fn globs(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|t| (*t).to_owned()).collect()
}

#[test]
fn a_regex_searches_anywhere() {
    let regex = compile_regex("fetch", "N01", "k").unwrap();
    assert!(regex.is_match("  await fetch(url)"));
}

#[test]
fn a_bad_regex_names_the_rule_and_the_key() {
    let key = format!("{SET_KEY}.name_regex");
    let error = compile_regex("^(get", "N01", &key).unwrap_err();
    assert_eq!(error.rule, "N01");
    assert_eq!(error.key, key);
    assert_ne!(error.detail, "");
    assert!(!error.detail.contains('\n'), "{:?}", error.detail);
}

#[test]
fn a_star_stays_in_one_folder() {
    let set = compile_globs(&globs(&["internal/*.go"]), "N01", "k").unwrap();
    assert!(set.is_match("internal/user.go"));
    assert!(!set.is_match("internal/db/user.go"));
}

#[test]
fn a_double_star_crosses_folders() {
    let set = compile_globs(&globs(&["internal/**"]), "N01", "k").unwrap();
    assert!(set.is_match("internal/db/user.go"));
    assert!(!set.is_match("cmd/main.go"));
}

#[test]
fn a_bad_glob_names_its_position_in_the_paths() {
    let key = format!("{SET_KEY}.paths");
    let error = compile_globs(&globs(&["src/**", "src/[a"]), "N01", &key).unwrap_err();
    assert_eq!(error.rule, "N01");
    assert_eq!(error.key, format!("{key}[1]"));
    assert_ne!(error.detail, "");
}
