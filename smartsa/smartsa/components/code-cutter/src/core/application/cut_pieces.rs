use super::unit_parser::UnitParser;
use crate::core::domain::changed_file::{ChangedFile, lines_of};
use crate::core::domain::code_unit::{CodeUnit, UnitKind};
use crate::core::domain::language::Language;
use crate::core::domain::package::package_from_path;
use crate::core::domain::piece::{BeforeCode, Piece, ShortForm};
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
            moved: false,
        };
        let mut pieces: Vec<Piece> = kept_units(&units)
            .into_iter()
            .filter(|unit| unit.kind == UnitKind::Method)
            .map(|unit| cutter.unit_piece(unit))
            .collect();
        pieces.sort_by_key(|piece| piece.first_line);
        pieces
    }

    /// The package piece of `folder` (with or without a trailing `/`) from
    /// the code files of one language directly in it; `None` with no code
    /// file.
    #[must_use]
    pub fn package_piece(&self, folder: &str, files: &[ChangedFile]) -> Option<Piece> {
        let folder = folder.trim_end_matches('/');
        let mut files: Vec<&ChangedFile> = files.iter().collect();
        files.sort_by(|a, b| a.path.cmp(&b.path));
        let (first, language) = files.iter().find_map(|file| {
            Language::from_path(&file.path)
                .filter(|language| !language.is_config())
                .map(|language| (*file, language))
        })?;
        let mut lines: Vec<String> = Vec::new();
        for file in files.iter().filter(|file| {
            Language::from_path(&file.path).is_some_and(|other| other.id() == language.id())
        }) {
            lines.push(format!("// {}", file.base_name()));
            let found = Language::from_path(&file.path).unwrap_or(language);
            lines.extend(declarations(
                &self.parser.units(found, &file.text),
                &file.text,
            ));
        }
        let package = self.folder_package(language, folder, first);
        let count = u32::try_from(lines.len()).unwrap_or(u32::MAX);
        Some(Piece {
            path: format!("{folder}/"),
            language,
            scope: Scope::Package,
            name: package.clone(),
            text: lines.join("\n"),
            first_line: 1,
            last_line: count,
            changed_lines: (1..=count).collect(),
            place: package.clone(),
            package,
            class: String::new(),
            function: String::new(),
            signature: String::new(),
            before: None,
            message: None,
            short: None,
        })
    }

    /// The package of a folder: the declared package of its first file in
    /// Java and Go, else the module path of the folder itself.
    fn folder_package(&self, language: Language, folder: &str, first: &ChangedFile) -> String {
        let stand_in = match language {
            Language::Rust => format!("{folder}/mod.rs"),
            Language::Python => format!("{folder}/__init__.py"),
            Language::TypeScript | Language::Tsx => return folder.to_owned(),
            _ => return self.parser.package(language, &first.text),
        };
        package_from_path(language, &stand_in).unwrap_or_default()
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
        let moved = self
            .parser
            .package_line(language, &file.text)
            .is_some_and(|line| changed.contains(&line));
        let cutter = FileCutter {
            file,
            language,
            changed: &changed,
            units: &units,
            package,
            moved,
        };
        let mut pieces: Vec<Piece> = kept
            .iter()
            .filter(|unit| cutter.touched(unit))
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

/// A change piece for every changed outermost method and a class change
/// piece for every changed outermost class, each matched with its twin of
/// the old text.
fn change_pieces(
    cutter: &FileCutter<'_>,
    units: &[CodeUnit],
    old_units: &[CodeUnit],
    before: &str,
) -> Vec<Piece> {
    let mut pieces = twin_pieces(
        cutter,
        &outer_methods(units),
        &outer_methods(old_units),
        before,
        Scope::Change,
    );
    pieces.extend(twin_pieces(
        cutter,
        &outer_classes(units),
        &outer_classes(old_units),
        before,
        Scope::ClassChange,
    ));
    pieces
}

/// A piece of `scope` for every changed unit of `current` matched, by name
/// and then by order among units of that name, with a unit of `old`.
fn twin_pieces(
    cutter: &FileCutter<'_>,
    current: &[&CodeUnit],
    old: &[&CodeUnit],
    before: &str,
    scope: Scope,
) -> Vec<Piece> {
    current
        .iter()
        .enumerate()
        .filter(|(_, unit)| cutter.touched(unit))
        .filter_map(|(index, unit)| {
            let order = current[..index]
                .iter()
                .filter(|other| other.name == unit.name)
                .count();
            let old = old
                .iter()
                .filter(|other| other.name == unit.name)
                .nth(order)?;
            let piece = cutter.unit_piece(unit);
            let short = piece.short.map(|short| ShortForm {
                before: Some(outline(before, old)),
                ..short
            });
            Some(Piece {
                scope,
                short,
                before: Some(BeforeCode {
                    text: lines_of(before, old.start_line, old.end_line),
                    first_line: old.start_line,
                }),
                message: cutter.file.message.clone(),
                ..piece
            })
        })
        .collect()
}

/// The short form of the class `unit` of `text`: its declaration line, then
/// the first line of each direct member, each with its file line, in order.
fn outline(text: &str, unit: &CodeUnit) -> Vec<(u32, String)> {
    let mut numbers: Vec<u32> = std::iter::once(unit.header_line)
        .chain(unit.member_lines.iter().copied())
        .filter(|line| *line > 0)
        .collect();
    numbers.sort_unstable();
    numbers.dedup();
    numbers
        .into_iter()
        .map(|line| (line, lines_of(text, line, line)))
        .collect()
}

/// The declaration line of each outermost class and the signature of each
/// outermost function of a file, in file order.
fn declarations(units: &[CodeUnit], text: &str) -> Vec<String> {
    let mut outer: Vec<&CodeUnit> = units
        .iter()
        .filter(|unit| !units.iter().any(|other| other.holds(unit)))
        .collect();
    outer.sort_by_key(|unit| unit.start_byte);
    outer
        .into_iter()
        .map(|unit| match unit.kind {
            UnitKind::Class => lines_of(text, unit.header_line, unit.header_line)
                .trim()
                .to_owned(),
            UnitKind::Method => unit.signature.clone(),
        })
        .filter(|line| !line.is_empty())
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

/// The classes no unit holds, in file order.
fn outer_classes(units: &[CodeUnit]) -> Vec<&CodeUnit> {
    let mut classes: Vec<&CodeUnit> = kept_units(units)
        .into_iter()
        .filter(|unit| unit.kind == UnitKind::Class)
        .collect();
    classes.sort_by_key(|unit| unit.start_byte);
    classes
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
    /// The file's package declaration or package clause is a changed line.
    moved: bool,
}

impl FileCutter<'_> {
    /// Whether a kept unit counts as changed: it holds a changed line, or
    /// it is an outermost class of a file whose package line changed.
    fn touched(&self, unit: &CodeUnit) -> bool {
        (self.moved && unit.kind == UnitKind::Class)
            || self.changed.iter().any(|line| unit.holds_line(*line))
    }

    fn unit_piece(&self, unit: &CodeUnit) -> Piece {
        let scope = match unit.kind {
            UnitKind::Method => Scope::Method,
            UnitKind::Class => Scope::Class,
        };
        let piece = self.piece(
            scope,
            unit.name.clone(),
            (unit.start_line, unit.end_line),
            self.facts(Some(unit)),
        );
        let short = (unit.kind == UnitKind::Class).then(|| ShortForm {
            lines: outline(&self.file.text, unit),
            before: None,
        });
        Piece { short, ..piece }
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
            short: None,
        }
    }
}

#[cfg(test)]
#[path = "cut_pieces_test.rs"]
mod cut_pieces_test;
