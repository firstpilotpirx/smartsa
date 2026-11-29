use std::collections::HashSet;

use super::check_failure::CheckFailure;
use super::key_path::KeyPath;
use super::language_set::LanguageSet;
use super::line_limit::LineLimit;
use super::pair_kind::PairKind;
use super::rule_prompt::RulePrompt;
use super::scope::Scope;
use super::severity::Severity;

/// One rule: one yes/no question to the model about a piece of code.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each bool is one independent rule file field"
)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub severity: Severity,
    pub scope: Scope,
    pub lines: Option<LineLimit>,
    pub votes: u32,
    pub quote_required: bool,
    pub callee_signatures: bool,
    /// The rule is paired only with a piece that has a commit message.
    pub needs_message: bool,
    /// A finding on an unchanged line is kept when only changed lines are reported.
    pub report_unchanged_lines: bool,
    /// The second piece of a two-file rule; `None` is a one-piece rule.
    pub pair: Option<PairKind>,
    pub prompt: RulePrompt,
    pub language_sets: Vec<LanguageSet>,
}

impl Rule {
    /// Checks what the decoder cannot: `votes` at least 1, `lines.min` at most
    /// `lines.max`, each language in one language set only, a `pair` only with
    /// the method scope, `pair_paths` only with a `pair`.
    ///
    /// # Errors
    ///
    /// The first failed check, with the key path at fault.
    pub fn check(&self) -> Result<(), CheckFailure> {
        let key = KeyPath::root().key("rules").key(&self.id);
        self.check_pair(&key)?;
        if self.votes < 1 {
            return Err(CheckFailure::VotesBelowOne {
                key: key.key("votes"),
            });
        }
        if self.lines.is_some_and(|lines| !lines.is_ordered()) {
            return Err(CheckFailure::LinesMinAboveMax {
                key: key.key("lines").key("min"),
            });
        }
        let mut seen: HashSet<&str> = HashSet::new();
        for (position, set) in self.language_sets.iter().enumerate() {
            if let Some(language) = set.languages.iter().find(|l| seen.contains(l.as_str())) {
                return Err(CheckFailure::LanguageInTwoSets {
                    rule: self.id.clone(),
                    language: language.clone(),
                    key: key.key("language_sets").index(position).key("languages"),
                });
            }
            seen.extend(set.languages.iter().map(String::as_str));
        }
        Ok(())
    }

    fn check_pair(&self, key: &KeyPath) -> Result<(), CheckFailure> {
        if self.pair.is_some() && self.scope != Scope::Method {
            return Err(CheckFailure::PairNeedsMethodScope {
                scope: self.scope.as_str().to_owned(),
                key: key.key("pair"),
            });
        }
        if self.pair.is_none()
            && let Some(position) = self
                .language_sets
                .iter()
                .position(|set| set.pair_paths.is_some())
        {
            return Err(CheckFailure::PairPathsWithoutPair {
                key: key.key("language_sets").index(position).key("pair_paths"),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "rule_test.rs"]
mod rule_test;
