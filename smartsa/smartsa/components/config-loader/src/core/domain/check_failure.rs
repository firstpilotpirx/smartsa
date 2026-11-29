use super::key_path::KeyPath;

/// A value the domain refuses, with the key path at fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckFailure {
    /// `key` is the `languages` of the second set that holds `language`.
    LanguageInTwoSets {
        rule: String,
        language: String,
        key: KeyPath,
    },
    /// `key` is the `votes` of the rule.
    VotesBelowOne { key: KeyPath },
    /// `key` is the `min` of the limit.
    LinesMinAboveMax { key: KeyPath },
    /// `key` is the `pair` of a rule whose scope is not `method`.
    PairNeedsMethodScope { scope: String, key: KeyPath },
    /// `key` is the `pair_paths` of a language set of a rule with no `pair`.
    PairPathsWithoutPair { key: KeyPath },
}

impl CheckFailure {
    /// The key path at fault.
    #[must_use]
    pub fn key(&self) -> &KeyPath {
        match self {
            Self::LanguageInTwoSets { key, .. }
            | Self::VotesBelowOne { key }
            | Self::LinesMinAboveMax { key }
            | Self::PairNeedsMethodScope { key, .. }
            | Self::PairPathsWithoutPair { key } => key,
        }
    }

    /// Why the value is refused, in words.
    #[must_use]
    pub fn what(&self) -> String {
        match self {
            Self::LanguageInTwoSets { language, .. } => {
                format!("language {language} is in two language sets")
            }
            Self::VotesBelowOne { .. } => "votes must be 1 or more".to_owned(),
            Self::LinesMinAboveMax { .. } => "lines.min is above lines.max".to_owned(),
            Self::PairNeedsMethodScope { scope, .. } => {
                format!("a pair needs the method scope, the rule has the {scope} scope")
            }
            Self::PairPathsWithoutPair { .. } => {
                "pair_paths needs a pair; this rule has pair: null".to_owned()
            }
        }
    }
}

#[cfg(test)]
#[path = "check_failure_test.rs"]
mod check_failure_test;
