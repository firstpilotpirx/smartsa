use std::collections::HashMap;
use std::path::Path;

use super::code_cutting::CodeCutting;
use super::pair_files::PairFiles;
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::mode::Mode;
use crate::core::domain::pair::Pair;
use crate::core::domain::pairing::{NoPair, Pairing};
use crate::core::domain::piece::Piece;
use crate::core::domain::rule_filter::RuleFilter;

/// The run's code that pairing reads: the pieces, the changed files and
/// where to read a pair file that is not one of them.
pub struct PairSources<'a> {
    pub cwd: &'a Path,
    pub mode: &'a Mode,
    pub files: &'a [ChangedFile],
    pub pieces: &'a [Piece],
    pub rules: &'a [RuleFilter],
}

/// Gives each pair of a two-file rule its pairing: the tested method of the
/// first candidate pair file that exists (a changed file first, else the
/// working tree), or why there is none. Pairs of one-piece rules stay as
/// they are. A piece is paired once per set of pair paths.
pub fn pair_up(
    mut pairs: Vec<Pair>,
    sources: &PairSources<'_>,
    cutting: &dyn CodeCutting,
    pair_files: &dyn PairFiles,
) -> Vec<Pair> {
    let mut found: HashMap<(usize, Option<Vec<String>>), Pairing> = HashMap::new();
    for pair in &mut pairs {
        let Some(rule) = sources.rules.iter().find(|rule| rule.id == pair.rule_id) else {
            continue;
        };
        if rule.pair.is_none() {
            continue;
        }
        let Some(piece) = sources.pieces.get(pair.piece) else {
            continue;
        };
        let patterns = rule
            .language_sets
            .iter()
            .find(|set| set.languages.contains(&piece.language))
            .and_then(|set| set.pair_paths.clone());
        let pairing = found
            .entry((pair.piece, patterns.clone()))
            .or_insert_with(|| pairing_of(piece, patterns, sources, cutting, pair_files))
            .clone();
        pair.pairing = Some(pairing);
    }
    pairs
}

fn pairing_of(
    piece: &Piece,
    patterns: Option<Vec<String>>,
    sources: &PairSources<'_>,
    cutting: &dyn CodeCutting,
    pair_files: &dyn PairFiles,
) -> Pairing {
    let file = cutting
        .pair_candidates(&piece.path, &piece.language, patterns)
        .into_iter()
        .find_map(|path| pair_file(&path, sources, pair_files));
    let Some(file) = file else {
        return Pairing::Missing(NoPair::NoPairFile);
    };
    cutting
        .tested_piece(piece, &file)
        .map_or(Pairing::Missing(NoPair::NoTestedMethod), |tested| {
            Pairing::Found(Box::new(tested))
        })
}

/// The changed file at `path`, else the working-tree file with no changed
/// lines; `None` when neither exists.
fn pair_file(
    path: &str,
    sources: &PairSources<'_>,
    pair_files: &dyn PairFiles,
) -> Option<ChangedFile> {
    if let Some(file) = sources.files.iter().find(|file| file.path == path) {
        return Some(file.clone());
    }
    pair_files
        .read(sources.cwd, sources.mode, path)
        .map(|text| ChangedFile {
            path: path.to_owned(),
            text,
            changed_lines: Vec::new(),
            whole_file: false,
            before_text: None,
            message: None,
        })
}

#[cfg(test)]
#[path = "pair_up_test.rs"]
mod pair_up_test;
