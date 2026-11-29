use super::language::Language;
use super::piece::Piece;

/// The facts of a test piece that finding its tested method needs.
#[derive(Debug, Clone, Copy)]
pub struct TestPiece<'a> {
    pub path: &'a str,
    pub first_line: u32,
    pub name: &'a str,
    pub text: &'a str,
    pub language: Language,
}

/// The method of `methods` (the method pieces of the pair file, in file
/// order) that the test calls by name, never the test itself or another
/// test: the one whose name the test's name holds (case, `_` and spaces
/// ignored); when several or none are held, the longest name; when still
/// tied, the first in the file.
#[must_use]
pub fn tested_method(test: &TestPiece<'_>, methods: Vec<Piece>) -> Option<Piece> {
    let called = called_names(test.text);
    let candidates: Vec<Piece> = methods
        .into_iter()
        .filter(|method| !(method.path == test.path && method.first_line == test.first_line))
        .filter(|method| !is_test(method.language, &method.name, &method.text))
        .filter(|method| called.contains(&method.name))
        .collect();
    let test_key = key(test.name);
    let held: Vec<&Piece> = candidates
        .iter()
        .filter(|method| test_key.contains(&key(&method.name)))
        .collect();
    let pool: Vec<&Piece> = if held.is_empty() {
        candidates.iter().collect()
    } else {
        held
    };
    let mut best: Option<&Piece> = None;
    for method in pool {
        if best.is_none_or(|kept| method.name.chars().count() > kept.name.chars().count()) {
            best = Some(method);
        }
    }
    best.cloned()
}

/// A name as the pick compares it: lowercased, `_` and spaces removed.
fn key(name: &str) -> String {
    name.chars()
        .filter(|c| *c != '_' && !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Every identifier of `text` followed by optional spaces and `(`, with no
/// identifier character before it, once each in text order.
#[must_use]
pub fn called_names(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut names: Vec<String> = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        let starts = is_name_char(chars[at])
            && !chars[at].is_ascii_digit()
            && (at == 0 || !is_name_char(chars[at - 1]));
        if !starts {
            at += 1;
            continue;
        }
        let start = at;
        while at < chars.len() && is_name_char(chars[at]) {
            at += 1;
        }
        let mut next = at;
        while next < chars.len() && (chars[next] == ' ' || chars[next] == '\t') {
            next += 1;
        }
        if chars.get(next) == Some(&'(') {
            let name: String = chars[start..at].iter().collect();
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names
}

/// Whether a method piece is a test: a Java method with a test annotation, a
/// Go function whose name starts with `Test`, a Python function whose name
/// starts with `test`, a Rust function with a test attribute, a TypeScript
/// test callback.
#[must_use]
pub fn is_test(language: Language, name: &str, text: &str) -> bool {
    match language {
        Language::Java => prefix_lines(text).any(|line| {
            ["@Test", "@ParameterizedTest"].iter().any(|mark| {
                line.strip_prefix(mark)
                    .is_some_and(|rest| !rest.starts_with(is_name_char))
            })
        }),
        Language::Go => name.starts_with("Test"),
        Language::Python => name.starts_with("test"),
        Language::Rust => prefix_lines(text)
            .any(|line| line.starts_with("#[test]") || line.starts_with("#[tokio::test")),
        Language::TypeScript | Language::Tsx => {
            let first = text.lines().next().unwrap_or_default().trim_start();
            ["it", "test"].iter().any(|call| {
                first
                    .strip_prefix(call)
                    .is_some_and(|rest| rest.trim_start().starts_with('('))
            })
        }
        _ => false,
    }
}

/// The trimmed lines above a unit's header: annotations, attributes and
/// comments.
fn prefix_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().map(str::trim).take_while(|line| {
        ["@", "#[", "//", "/*", "*"]
            .iter()
            .any(|start| line.starts_with(start))
    })
}

#[cfg(test)]
#[path = "tested_method_test.rs"]
mod tested_method_test;
