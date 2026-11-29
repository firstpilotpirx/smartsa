use super::origin::Origin;

/// Why the settings could not be loaded; each variant names the key at fault
/// and the layer it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    /// No settings file at the path, as the user would write it.
    NotFound { path: String },
    /// A layer's text is not valid YAML.
    Parse { origin: Origin, message: String },
    /// A key no setting has; `key` as the layer wrote it.
    UnknownKey { key: String, origin: Origin },
    /// A required key is missing.
    MissingKey { key: String, origin: Origin },
    /// A value of the wrong type or outside its allowed values.
    BadValue {
        key: String,
        origin: Origin,
        value: String,
        allowed: Vec<String>,
    },
    /// One language in two language sets of one rule.
    LanguageInTwoSets {
        rule: String,
        language: String,
        origin: Origin,
    },
    /// Rule bodies under the top-level `rules` key of the settings file, the
    /// form of earlier versions.
    OldRulesForm { origin: Origin },
    /// An API key written in the settings file; `var` is where it belongs.
    ApiKeyInFile {
        key: String,
        origin: Origin,
        var: String,
    },
    /// An entry of the rules setting, `--rule` or `--skip-rule` that selects
    /// no available rule; `known` holds the available ids.
    UnknownRuleId {
        id: String,
        origin: Origin,
        known: Vec<String>,
    },
    /// A rule or settings value the domain refuses (`what` says why).
    BadRule {
        key: String,
        origin: Origin,
        what: String,
    },
    /// Two rule files hold one id.
    RuleIdClash {
        id: String,
        first: Origin,
        second: Origin,
    },
    /// A rule file whose id differs from its file name without the extension.
    RuleIdMismatch {
        file: Origin,
        id: String,
        stem: String,
    },
    /// A rule id that is not capital letters followed by two or more digits.
    BadRuleId { file: Origin, id: String },
    /// A rule path that does not exist, with the layer that named it.
    RulePathNotFound { path: String, origin: Origin },
}

impl ConfigError {
    /// What went wrong: the text after `error: `.
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::NotFound { path } => format!("no settings file {path}"),
            Self::Parse { origin, message } => format!("{origin}: {message}"),
            Self::UnknownKey { key, origin } => format!("unknown setting {key} (from {origin})"),
            Self::MissingKey { key, origin } => format!("{origin}: {key}: missing"),
            Self::BadValue {
                key, origin, value, ..
            } => format!("{origin}: {key}: bad value {value}"),
            Self::LanguageInTwoSets {
                rule,
                language,
                origin,
            } => format!("{origin}: rules.{rule}: language {language} is in two language sets"),
            Self::OldRulesForm { origin } => {
                format!("{origin}: rules: rule bodies no longer live in the settings file")
            }
            Self::ApiKeyInFile { key, origin, .. } => {
                format!("{origin}: {key}: an API key does not belong in the settings file")
            }
            Self::UnknownRuleId { id, origin, .. } => {
                let from = match origin {
                    Origin::Flag(flag) => flag.clone(),
                    other => other.to_string(),
                };
                format!("unknown rule or prefix {id} (from {from})")
            }
            Self::BadRule { key, origin, what } => format!("{origin}: {key}: {what}"),
            Self::RuleIdClash { id, first, second } => {
                format!("two rule files have the id {id}: {first} and {second}")
            }
            Self::RuleIdMismatch { file, id, stem } => {
                format!("{file}: id {id} does not match the file name {stem}")
            }
            Self::BadRuleId { file, id } => {
                format!("{file}: id {id} is not capital letters and two or more digits")
            }
            Self::RulePathNotFound { path, origin } => {
                format!("rule path {path} does not exist (from {origin})")
            }
        }
    }

    /// What to do: the text after `hint: `.
    #[must_use]
    pub fn hint(&self) -> String {
        match self {
            Self::NotFound { .. } => {
                "create smartsa.yaml (see docs/smartsa.example.yaml) or name one with -c".to_owned()
            }
            Self::Parse { .. } => "fix the YAML at the place the error names".to_owned(),
            Self::UnknownKey { .. } => {
                "check the spelling; smartsa --print-config lists every key".to_owned()
            }
            Self::MissingKey { key, .. } => format!("add {key}; set an unused field to null"),
            Self::BadValue { key, allowed, .. } => {
                if allowed.is_empty() {
                    format!("give {key} a value of the right type")
                } else {
                    format!("use one of: {}", allowed.join(", "))
                }
            }
            Self::LanguageInTwoSets { rule, language, .. } => {
                format!("list {language} in only one language set of rule {rule}")
            }
            Self::OldRulesForm { .. } => "move each rule to its own file under a folder in settings.rule_paths; turn rules on with settings.rules".to_owned(),
            Self::ApiKeyInFile { var, .. } => {
                format!("put the key in the environment variable {var} (llm_api_key_env)")
            }
            Self::UnknownRuleId { known, .. } => {
                let mut sorted = known.clone();
                sorted.sort();
                format!("use one of: {}", sorted.join(", "))
            }
            Self::BadRule { key, .. } => format!("fix the value of {key}"),
            Self::RuleIdClash { .. } => {
                "give your rule an id with letters no built-in group uses (C, D, DD, E, J, K, L, N, P, S, T, U, X)"
                    .to_owned()
            }
            Self::RuleIdMismatch { id, stem, .. } => {
                format!("name the file {id}.yaml or set id: {stem}")
            }
            Self::BadRuleId { .. } => {
                "use capital letters and two or more digits, such as P01, and name the file after it"
                    .to_owned()
            }
            Self::RulePathNotFound { .. } => {
                "create the folder or fix settings.rule_paths".to_owned()
            }
        }
    }
}

#[cfg(test)]
#[path = "config_error_test.rs"]
mod config_error_test;
