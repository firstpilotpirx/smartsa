use std::path::Path;
use std::sync::Arc;

use crate::adapters::secondary::report::gateway::gateway_reporting::GatewayReporting;
use crate::core::application::changed_code::ChangedCode;
use crate::core::application::code_cutting::CodeCutting;
use crate::core::application::pair_checking::{CheckInput, CheckOutput, PairChecking};
use crate::core::application::rule_choice::RuleChoice;
use crate::core::application::rule_selection::RuleSelection;
use crate::core::application::run_failure::RunFailure;
use crate::core::application::run_ports::RunPorts;
use crate::core::domain::changed_file::ChangedFile;
use crate::core::domain::mode::Mode;
use crate::core::domain::pair::Pair;
use crate::core::domain::piece::{Piece, PieceFacts};
use crate::core::domain::scope::Scope;

/// Fake changed code, cutting and rule selection fed from the fixture text:
/// one `piece` line per piece the run cuts, whatever the mode:
///
/// ```text
/// piece: src/billing/invoice.go | go | method | TotalFor | 12 | 30
/// ```
///
/// The changed files are the pieces' paths; the selection pairs each piece
/// with every enabled rule of its scope that the only and skip lists keep.
#[derive(Debug, Clone, Default)]
pub struct FixtureCode {
    pieces: Vec<Piece>,
}

impl FixtureCode {
    /// The code the fixture text describes; no text is no changed code.
    #[must_use]
    pub fn from_text(text: Option<&str>) -> Self {
        let pieces = text
            .unwrap_or_default()
            .lines()
            .filter_map(|line| line.strip_prefix("piece: "))
            .filter_map(piece)
            .collect();
        Self { pieces }
    }

    /// The run ports: the changed code, cutting, selection and checking
    /// served by this fake, the real report writer.
    #[must_use]
    pub fn ports(self) -> RunPorts {
        let fake = Arc::new(self);
        RunPorts {
            changed: fake.clone(),
            cutting: fake.clone(),
            selection: fake.clone(),
            checking: fake,
            reporting: Arc::new(GatewayReporting::new()),
        }
    }
}

/// The fake check: the model finds nothing.
impl PairChecking for FixtureCode {
    fn check(
        &self,
        input: &CheckInput,
        step: &mut dyn FnMut(&str, &str),
    ) -> Result<CheckOutput, RunFailure> {
        for item in &input.items {
            step(&item.rule.id, &item.piece.path);
        }
        Ok(CheckOutput {
            calls: input
                .items
                .iter()
                .map(|item| u64::from(item.rule.votes))
                .sum(),
            ..CheckOutput::default()
        })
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
    })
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
            })
            .collect())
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
}

impl RuleSelection for FixtureCode {
    fn select(&self, choice: &RuleChoice, pieces: &[Piece]) -> Result<Vec<Pair>, RunFailure> {
        let runs = |id: &String| {
            (choice.only_rules.is_empty() || choice.only_rules.contains(id))
                && !choice.skip_rules.contains(id)
        };
        Ok(pieces
            .iter()
            .enumerate()
            .flat_map(|(index, piece)| {
                choice
                    .rules
                    .iter()
                    .filter(move |rule| {
                        rule.enabled && rule.scope == piece.scope.as_str() && runs(&rule.id)
                    })
                    .map(move |rule| Pair {
                        piece: index,
                        rule_id: rule.id.clone(),
                        rule_name: rule.name.clone(),
                        votes: rule.votes,
                    })
            })
            .collect())
    }
}
