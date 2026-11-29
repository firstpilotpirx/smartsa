use super::unit_parser::UnitParser;
use crate::core::domain::changed_file::{ChangedFile, lines_of};
use crate::core::domain::code_unit::{CodeUnit, UnitKind};
use crate::core::domain::language::Language;
use crate::core::domain::package::package_from_path;
use crate::core::domain::piece::{BeforeCode, Piece};
use crate::core::domain::scope::Scope;

/// Cuts changed files into diff, method, change, class and file pieces.
pub struct CutPieces {
    parser: Box<dyn UnitParser>,
}

impl CutPieces {
    #[must_use]
    pub fn new(parser: Box<dyn UnitParser>) -> Self {
        Self { parser }
    }

    /// The pieces of every file in file order; in a file by first line, then
    /// scope in the order diff, method, change, class, file.
    #[must_use]
    pub fn cut(&self, files: &[ChangedFile]) -> Vec<Piece> {
        files.iter().flat_map(|file| self.cut_file(file)).collect()
    }

    /// Every method piece of `file`, changed or not, in file order; each with
    /// the file's changed lines within it.
    #[must_use]
    pub fn methods(&self, file: &ChangedFile) -> Vec<Piece> {
        let Some(language) = Language::from_path(&file.path) else {
            return Vec::new();
        };
        let changed = file.changed();
        let units = self.parser.units(language, &file.text);
        let package = package_from_path(language, &file.path)
            .unwrap_or_else(|| self.parser.package(language, &file.text));
        let cutter = FileCutter {
            file,
            language,
            changed: &changed,
            units: &units,
            package,
        };
        let mut pieces: Vec<Piece> = kept_units(&units)
            .into_iter()
            .filter(|unit| unit.kind == UnitKind::Method)
            .map(|unit| cutter.unit_piece(unit))
            .collect();
        pieces.sort_by_key(|piece| piece.first_line);
        pieces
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
        let package = package_from_path(language, &file.path)
            .unwrap_or_else(|| self.parser.package(language, &file.text));
        let cutter = FileCutter {
            file,
            language,
            changed: &changed,
            units: &units,
            package,
        };
        let mut pieces: Vec<Piece> = kept
            .iter()
            .filter(|unit| changed.iter().any(|line| unit.holds_line(*line)))
            .map(|unit| cutter.unit_piece(unit))
            .collect();
        pieces.push(cutter.piece(
            Scope::File,
            file.base_name().to_owned(),
            (1, file.line_count()),
            Facts::default(),
        ));
        if !file.whole_file {
            pieces.extend(runs(&changed).into_iter().map(|(first, last)| {
                let unit = innermost(&kept, first);
                let name = unit.map_or_else(|| file.base_name().to_owned(), |u| u.name.clone());
                cutter.piece(Scope::Diff, name, (first, last), cutter.facts(unit))
            }));
            if let Some(before) = &file.before_text {
                let old_units = self.parser.units(language, before);
                pieces.extend(change_pieces(&cutter, &units, &old_units, before));
            }
        }
        pieces.sort_by_key(|piece| (piece.first_line, piece.scope));
        pieces
    }
}

/// A change piece for every changed outermost method matched, by name and
/// then by order among methods of that name, with an outermost method of
/// the old text.
fn change_pieces(
    cutter: &FileCutter<'_>,
    units: &[CodeUnit],
    old_units: &[CodeUnit],
    before: &str,
) -> Vec<Piece> {
    let methods = outer_methods(units);
    let old_methods = outer_methods(old_units);
    methods
        .iter()
        .enumerate()
        .filter(|(_, unit)| cutter.changed.iter().any(|line| unit.holds_line(*line)))
        .filter_map(|(index, unit)| {
            let order = methods[..index]
                .iter()
                .filter(|other| other.name == unit.name)
                .count();
            let old = old_methods
                .iter()
                .filter(|other| other.name == unit.name)
                .nth(order)?;
            Some(Piece {
                scope: Scope::Change,
                before: Some(BeforeCode {
                    text: lines_of(before, old.start_line, old.end_line),
                    first_line: old.start_line,
                }),
                message: cutter.file.message.clone(),
                ..cutter.unit_piece(unit)
            })
        })
        .collect()
}

/// The methods no other method holds, in file order.
fn outer_methods(units: &[CodeUnit]) -> Vec<&CodeUnit> {
    let mut methods: Vec<&CodeUnit> = kept_units(units)
        .into_iter()
        .filter(|unit| unit.kind == UnitKind::Method)
        .collect();
    methods.sort_by_key(|unit| unit.start_byte);
    methods
}

/// The methods no other method holds, then the classes no unit holds.
fn kept_units(units: &[CodeUnit]) -> Vec<&CodeUnit> {
    let methods = units.iter().filter(|unit| {
        unit.kind == UnitKind::Method
            && !units
                .iter()
                .any(|other| other.kind == UnitKind::Method && other.holds(unit))
    });
    let classes = units.iter().filter(|unit| {
        unit.kind == UnitKind::Class && !units.iter().any(|other| other.holds(unit))
    });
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

/// The innermost kept unit holding `line`.
fn innermost<'a>(kept: &[&'a CodeUnit], line: u32) -> Option<&'a CodeUnit> {
    kept.iter()
        .copied()
        .filter(|unit| unit.holds_line(line))
        .min_by_key(|unit| unit.size())
}

/// The class, function and signature of a piece; empty when it has none.
#[derive(Default)]
struct Facts {
    class: String,
    function: String,
    signature: String,
}

/// Builds the pieces of one file.
struct FileCutter<'a> {
    file: &'a ChangedFile,
    language: Language,
    changed: &'a [u32],
    units: &'a [CodeUnit],
    package: String,
}

impl FileCutter<'_> {
    fn unit_piece(&self, unit: &CodeUnit) -> Piece {
        let scope = match unit.kind {
            UnitKind::Method => Scope::Method,
            UnitKind::Class => Scope::Class,
        };
        self.piece(
            scope,
            unit.name.clone(),
            (unit.start_line, unit.end_line),
            self.facts(Some(unit)),
        )
    }

    /// A method's class chain (a Go method's receiver), name and signature;
    /// a class's own chain; nothing without a unit.
    fn facts(&self, unit: Option<&CodeUnit>) -> Facts {
        let Some(unit) = unit else {
            return Facts::default();
        };
        match unit.kind {
            UnitKind::Method => Facts {
                class: if unit.receiver.is_empty() {
                    self.chain(unit, None)
                } else {
                    unit.receiver.clone()
                },
                function: unit.name.clone(),
                signature: unit.signature.clone(),
            },
            UnitKind::Class => Facts {
                class: self.chain(unit, Some(&unit.name)),
                ..Facts::default()
            },
        }
    }

    /// The names of the class units holding `unit`, outermost first, then
    /// `last`, joined by the language's separator.
    fn chain(&self, unit: &CodeUnit, last: Option<&str>) -> String {
        let mut holders: Vec<&CodeUnit> = self
            .units
            .iter()
            .filter(|other| other.kind == UnitKind::Class && other.holds(unit))
            .collect();
        holders.sort_by_key(|other| (other.start_byte, std::cmp::Reverse(other.size())));
        holders
            .iter()
            .map(|other| other.name.as_str())
            .chain(last)
            .collect::<Vec<_>>()
            .join(self.language.separator())
    }

    /// The package (left out for TypeScript), class and function, the
    /// non-empty ones joined by the separator.
    fn place(&self, facts: &Facts) -> String {
        let package = match self.language {
            Language::TypeScript | Language::Tsx => "",
            _ => self.package.as_str(),
        };
        [package, facts.class.as_str(), facts.function.as_str()]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(self.language.separator())
    }

    fn piece(&self, scope: Scope, name: String, lines: (u32, u32), facts: Facts) -> Piece {
        let (first_line, last_line) = lines;
        let place = self.place(&facts);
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
            package: self.package.clone(),
            class: facts.class,
            function: facts.function,
            signature: facts.signature,
            place,
            before: None,
            message: None,
        }
    }
}

#[cfg(test)]
#[path = "cut_pieces_test.rs"]
mod cut_pieces_test;
