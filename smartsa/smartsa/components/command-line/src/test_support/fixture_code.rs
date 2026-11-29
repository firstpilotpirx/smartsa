use std::path::Path;
use std::sync::Arc;

use crate::adapters::secondary::report::gateway::gateway_reporting::GatewayReporting;
use crate::adapters::secondary::stats::jsonl::json_lines_stats_log::JsonLinesStatsLog;
use crate::core::application::changed_code::ChangedCode;
use crate::core::application::code_cutting::CodeCutting;
use crate::core::application::pair_checking::{CheckInput, CheckOutput, PairChecking};
use crate::core::application::pair_files::PairFiles;
use crate::core::application::rule_choice::RuleChoice;
use crate::core::application::rule_selection::RuleSelection;
use crate::core::application::run_failure::RunFailure;
use crate::core::application::run_ports::RunPorts;
use crate::core::domain::call_line::{Answer, CallKind, CallLine};
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::decision::Decision;
use crate::core::domain::finding::Finding;
use crate::core::domain::mode::Mode;
use crate::core::domain::pair::Pair;
use crate::core::domain::piece::{Piece, PieceFacts};
use crate::core::domain::rule_filter::RuleFilter;
use crate::core::domain::scope::Scope;

/// Fake changed code, cutting, pairing and rule selection fed from the
/// fixture text: one `piece` line per piece the run cuts, whatever the mode;
/// one `file` line per unchanged working-tree file a pair may read; one
/// `tested` line per test and its tested method (test path, test name, pair
/// path, method name, first and last line):
///
/// ```text
/// piece: src/billing/invoice.go | go | method | TotalFor | 12 | 30
/// file: billing/invoice.go
/// tested: billing/invoice_test.go | TestTotal | billing/invoice.go | Total | 22 | 30
/// check: error
/// check: violation
/// ```
///
/// The changed files are the pieces' paths; the selection pairs each piece
/// with every turned-on rule of its scope. The candidate pair file of a test
/// file `x_test.ext` is `x.ext`; pair path patterns fill `{dir}`, `{stem}`
/// (the name without `_test`) and `{ext}`, and fold `..`.
#[derive(Debug, Clone, Default)]
pub struct FixtureCode {
    pieces: Vec<Piece>,
    files: Vec<String>,
    tested: Vec<(String, String, Piece)>,
    /// `check: error`: every call of the fake check fails.
    check_error: bool,
    /// `check: violation`: the fake check reports a violation for every pair.
    check_violation: bool,
}

impl FixtureCode {
    /// The code the fixture text describes; no text is no changed code.
    #[must_use]
    pub fn from_text(text: Option<&str>) -> Self {
        let lines: Vec<&str> = text.unwrap_or_default().lines().collect();
        let after = |prefix: &'static str| {
            lines
                .iter()
                .filter_map(move |line| line.strip_prefix(prefix))
                .map(str::trim)
        };
        Self {
            pieces: after("piece: ").filter_map(piece).collect(),
            files: after("file: ").map(str::to_owned).collect(),
            tested: after("tested: ").filter_map(tested).collect(),
            check_error: after("check: ").any(|value| value == "error"),
            check_violation: after("check: ").any(|value| value == "violation"),
        }
    }

    /// The run ports: the changed code, cutting, selection, pair files and
    /// checking served by this fake, the real report writer.
    #[must_use]
    pub fn ports(self) -> RunPorts {
        let fake = Arc::new(self);
        RunPorts {
            changed: fake.clone(),
            cutting: fake.clone(),
            selection: fake.clone(),
            pair_files: fake.clone(),
            checking: fake,
            reporting: Arc::new(GatewayReporting::new()),
            stats: Arc::new(JsonLinesStatsLog::new()),
        }
    }
}

/// The fake check: the model finds nothing; with `check: error` every
/// call fails and every pair stays unchecked; with `check: violation` every
/// pair is a violation at the piece's first line.
impl PairChecking for FixtureCode {
    fn check(
        &self,
        input: &CheckInput,
        step: &mut dyn FnMut(&str, &str),
    ) -> Result<CheckOutput, RunFailure> {
        for item in &input.items {
            step(&item.rule.id, &item.piece.path);
        }
        if self.check_error {
            return Ok(CheckOutput {
                unchecked: u64::try_from(input.items.len()).unwrap_or(u64::MAX),
                calls_made: input
                    .items
                    .iter()
                    .map(|item| CallLine {
                        rule_id: item.rule.id.clone(),
                        path: item.piece.path.clone(),
                        line: item.piece.first_line,
                        kind: CallKind::Unchecked,
                        answer: None,
                    })
                    .collect(),
                ..CheckOutput::default()
            });
        }
        let calls = input
            .items
            .iter()
            .map(|item| u64::from(item.rule.votes))
            .sum();
        if self.check_violation {
            return Ok(CheckOutput {
                calls,
                findings: input.items.iter().map(violation).collect(),
                calls_made: input
                    .items
                    .iter()
                    .map(|item| CallLine {
                        rule_id: item.rule.id.clone(),
                        path: item.piece.path.clone(),
                        line: item.piece.first_line,
                        kind: CallKind::Took(std::time::Duration::from_millis(1)),
                        answer: Some(Answer::Violation),
                    })
                    .collect(),
                ..CheckOutput::default()
            });
        }
        Ok(CheckOutput {
            calls,
            ..CheckOutput::default()
        })
    }
}

/// A violation of the item's rule at its piece's first line.
fn violation(item: &crate::core::domain::check_item::CheckItem) -> Finding {
    Finding {
        path: item.piece.path.clone(),
        line: item.piece.first_line,
        column: 1,
        severity: item.rule.severity.clone(),
        rule_id: item.rule.id.clone(),
        rule_name: item.rule.name.clone(),
        place: item.piece.name.clone(),
        quote: String::new(),
        reason: "the fake model reports a violation".to_owned(),
        pair: None,
    }
}

/// `src/a.go | go | method | Total | 12 | 30`.
fn piece(value: &str) -> Option<Piece> {
    let parts: Vec<&str> = value.split(" | ").map(str::trim).collect();
    let [path, language, scope, name, first, last] = parts.as_slice() else {
        return None;
    };
    let first_line: u32 = first.parse().ok()?;
    Some(Piece {
        path: (*path).to_owned(),
        language: (*language).to_owned(),
        scope: Scope::from_text(scope)?,
        name: (*name).to_owned(),
        text: String::new(),
        first_line,
        last_line: last.parse().ok()?,
        changed_lines: vec![first_line],
        facts: PieceFacts::default(),
        before: None,
        message: None,
    })
}

/// `a_test.go | TestTotal | a.go | Total | 22 | 30`: the test's path and
/// name, and its tested method as a piece with no changed line.
fn tested(value: &str) -> Option<(String, String, Piece)> {
    let parts: Vec<&str> = value.split(" | ").map(str::trim).collect();
    let [test_path, test_name, path, name, first, last] = parts.as_slice() else {
        return None;
    };
    let method = Piece {
        path: (*path).to_owned(),
        language: String::new(),
        scope: Scope::Method,
        name: (*name).to_owned(),
        text: String::new(),
        first_line: first.parse().ok()?,
        last_line: last.parse().ok()?,
        changed_lines: Vec::new(),
        facts: PieceFacts::default(),
        before: None,
        message: None,
    };
    Some(((*test_path).to_owned(), (*test_name).to_owned(), method))
}

impl ChangedCode for FixtureCode {
    fn read(
        &self,
        _cwd: &Path,
        _mode: &Mode,
        _stdin: &str,
        _exclude_paths: &[String],
    ) -> Result<Vec<ChangedFile>, RunFailure> {
        let mut paths: Vec<&str> = self.pieces.iter().map(|p| p.path.as_str()).collect();
        paths.sort_unstable();
        paths.dedup();
        Ok(paths
            .into_iter()
            .map(|path| ChangedFile {
                path: path.to_owned(),
                text: String::new(),
                changed_lines: Vec::new(),
                whole_file: false,
                before_text: None,
                message: None,
            })
            .collect())
    }

    fn top_commit(&self, _cwd: &Path, _mode: &Mode) -> Option<String> {
        None
    }
}

impl CodeCutting for FixtureCode {
    fn cut(&self, files: &[ChangedFile]) -> Vec<Piece> {
        self.pieces
            .iter()
            .filter(|piece| files.iter().any(|file| file.path == piece.path))
            .cloned()
            .collect()
    }

    fn pair_candidates(
        &self,
        path: &str,
        _language: &str,
        patterns: Option<Vec<String>>,
    ) -> Vec<String> {
        if let Some(patterns) = patterns {
            return patterns
                .iter()
                .map(|pattern| filled(pattern, path))
                .collect();
        }
        if path.contains("_test.") {
            vec![path.replacen("_test.", ".", 1)]
        } else {
            Vec::new()
        }
    }

    fn tested_piece(&self, test: &Piece, file: &ChangedFile) -> Option<Piece> {
        self.tested
            .iter()
            .find(|(path, name, method)| {
                *path == test.path && *name == test.name && method.path == file.path
            })
            .map(|(_, _, method)| method.clone())
    }
}

/// The pattern with the test file's folder, stem and extension, `..` folded.
fn filled(pattern: &str, path: &str) -> String {
    let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
    let (stem, ext) = file.rsplit_once('.').unwrap_or((file, ""));
    let stem = stem.strip_suffix("_test").unwrap_or(stem);
    let text = pattern
        .replace("{dir}", dir)
        .replace("{stem}", stem)
        .replace("{ext}", ext);
    let mut parts: Vec<&str> = Vec::new();
    for part in text.split('/') {
        match part {
            ".." => {
                parts.pop();
            }
            "" | "." => {}
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

impl PairFiles for FixtureCode {
    fn read(&self, _cwd: &Path, _mode: &Mode, path: &str) -> Option<String> {
        self.files.iter().any(|file| file == path).then(String::new)
    }
}

impl RuleSelection for FixtureCode {
    fn select(&self, choice: &RuleChoice, pieces: &[Piece]) -> Result<Vec<Pair>, RunFailure> {
        Ok(decide(choice, pieces)
            .filter(|(_, _, result)| *result == Decision::ASKED)
            .map(|(index, rule, _)| Pair {
                piece: index,
                rule_id: rule.id.clone(),
                rule_name: rule.name.clone(),
                votes: rule.votes,
                pairing: None,
            })
            .collect())
    }

    fn explain(&self, choice: &RuleChoice, pieces: &[Piece]) -> Result<Vec<Decision>, RunFailure> {
        Ok(decide(choice, pieces)
            .map(|(index, rule, result)| Decision {
                piece: index,
                rule_id: rule.id.clone(),
                result: result.to_owned(),
            })
            .collect())
    }
}

/// Each piece with every turned-on rule of its scope: `name_regex` when a
/// language set's name regex misses the piece's name (a leading `^` is a
/// prefix, else a part of the name), else `asked`.
fn decide<'a>(
    choice: &'a RuleChoice,
    pieces: &'a [Piece],
) -> impl Iterator<Item = (usize, &'a RuleFilter, &'static str)> + 'a {
    pieces.iter().enumerate().flat_map(move |(index, piece)| {
        choice
            .rules
            .iter()
            .filter(move |rule| rule.scope == piece.scope.as_str())
            .map(move |rule| {
                let missed = rule.language_sets.iter().any(|set| {
                    set.name_regex.as_deref().is_some_and(|regex| {
                        regex.strip_prefix('^').map_or_else(
                            || !piece.name.contains(regex),
                            |prefix| !piece.name.starts_with(prefix),
                        )
                    })
                });
                let result = if missed {
                    "name_regex"
                } else {
                    Decision::ASKED
                };
                (index, rule, result)
            })
    })
}
