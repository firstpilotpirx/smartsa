use super::compiled_rule::CompiledRule;
use super::compiled_set::CompiledSet;
use super::piece::Piece;

/// A method piece at line 10 whose length is the text's line count.
pub fn method_piece(path: &str, language: &str, name: &str, text: &str) -> Piece {
    let lines = u32::try_from(text.lines().count())
        .unwrap_or(u32::MAX)
        .max(1);
    Piece {
        path: path.to_owned(),
        language: language.to_owned(),
        scope: "method".to_owned(),
        name: name.to_owned(),
        text: text.to_owned(),
        first_line: 10,
        last_line: 10 + lines - 1,
        has_message: false,
        short_lines: None,
    }
}

/// A language set of `languages` with no paths and no regexes.
pub fn open_set(languages: &[&str]) -> CompiledSet {
    CompiledSet {
        languages: languages.iter().map(|l| (*l).to_owned()).collect(),
        paths: None,
        name: None,
        body: None,
        skip: None,
    }
}

/// A method rule with one open set of `languages`, 1 vote.
pub fn method_rule(id: &str, languages: &[&str]) -> CompiledRule {
    CompiledRule {
        id: id.to_owned(),
        name: format!("rule {id}"),
        scope: "method".to_owned(),
        lines: None,
        votes: 1,
        needs_message: false,
        sets: vec![open_set(languages)],
    }
}
