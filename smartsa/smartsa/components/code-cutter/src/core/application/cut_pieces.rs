use super::unit_parser::UnitParser;
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::code_unit::{CodeUnit, UnitKind};
use crate::core::domain::language::Language;
use crate::core::domain::piece::Piece;
use crate::core::domain::scope::Scope;

/// Cuts changed files into diff, method, class and file pieces.
pub struct CutPieces {
    parser: Box<dyn UnitParser>,
}

impl CutPieces {
    #[must_use]
    pub fn new(parser: Box<dyn UnitParser>) -> Self {
        Self { parser }
    }

    /// The pieces of every file in file order; in a file by first line, then
    /// scope in the order diff, method, class, file.
    #[must_use]
    pub fn cut(&self, files: &[ChangedFile]) -> Vec<Piece> {
        files.iter().flat_map(|file| self.cut_file(file)).collect()
    }

    fn cut_file(&self, file: &ChangedFile) -> Vec<Piece> {
        let Some(language) = Language::from_path(&file.path) else {
            return Vec::new();
        };
        let changed = file.changed();
        if changed.is_empty() {
            return Vec::new();
        }
        let units = self.parser.units(language, &file.text);
        let kept = kept_units(&units);
        let cutter = FileCutter {
            file,
            language,
            changed: &changed,
        };
        let mut pieces: Vec<Piece> = kept
            .iter()
            .filter(|unit| changed.iter().any(|line| unit.holds_line(*line)))
            .map(|unit| cutter.unit_piece(unit))
            .collect();
        pieces.push(cutter.piece(
            Scope::File,
            file.base_name().to_owned(),
            1,
            file.line_count(),
        ));
        if !file.whole_file {
            pieces.extend(runs(&changed).into_iter().map(|(first, last)| {
                cutter.piece(Scope::Diff, diff_name(&kept, file, first), first, last)
            }));
        }
        pieces.sort_by_key(|piece| (piece.first_line, piece.scope));
        pieces
    }
}

/// The methods no other method holds, then the classes no unit holds.
fn kept_units(units: &[CodeUnit]) -> Vec<&CodeUnit> {
    let methods = units.iter().filter(|unit| {
        unit.kind == UnitKind::Method
            && !units
                .iter()
                .any(|other| other.kind == UnitKind::Method && other.holds(unit))
    });
    let classes = units
        .iter()
        .filter(|unit| unit.kind == UnitKind::Class && !units.iter().any(|other| other.holds(unit)));
    methods.chain(classes).collect()
}

/// The runs of adjacent lines of `lines`, which are in order and each once.
fn runs(lines: &[u32]) -> Vec<(u32, u32)> {
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for &line in lines {
        match runs.last_mut() {
            Some((_, last)) if last.saturating_add(1) == line => *last = line,
            _ => runs.push((line, line)),
        }
    }
    runs
}

/// The innermost kept unit holding `line`, else the file's base name.
fn diff_name(kept: &[&CodeUnit], file: &ChangedFile, line: u32) -> String {
    kept.iter()
        .filter(|unit| unit.holds_line(line))
        .min_by_key(|unit| unit.size())
        .map_or_else(|| file.base_name().to_owned(), |unit| unit.name.clone())
}

/// Builds the pieces of one file.
struct FileCutter<'a> {
    file: &'a ChangedFile,
    language: Language,
    changed: &'a [u32],
}

impl FileCutter<'_> {
    fn unit_piece(&self, unit: &CodeUnit) -> Piece {
        let scope = match unit.kind {
            UnitKind::Method => Scope::Method,
            UnitKind::Class => Scope::Class,
        };
        self.piece(scope, unit.name.clone(), unit.start_line, unit.end_line)
    }

    fn piece(&self, scope: Scope, name: String, first_line: u32, last_line: u32) -> Piece {
        Piece {
            path: self.file.path.clone(),
            language: self.language,
            scope,
            name,
            text: self.file.lines_text(first_line, last_line),
            first_line,
            last_line,
            changed_lines: self
                .changed
                .iter()
                .copied()
                .filter(|line| (first_line..=last_line).contains(line))
                .collect(),
        }
    }
}

#[cfg(test)]
#[path = "cut_pieces_test.rs"]
mod cut_pieces_test;
