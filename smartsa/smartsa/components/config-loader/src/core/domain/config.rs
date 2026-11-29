use super::check_failure::CheckFailure;
use super::key_path::KeyPath;
use super::rule::Rule;
use super::settings::Settings;

/// The merged and decoded settings with the prompt templates and the rules
/// turned on, in available order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub settings: Settings,
    pub prompt_template: String,
    /// The template of the prompt for a change piece.
    pub change_prompt_template: String,
    /// The prompt template of a two-file rule's pair.
    pub pair_prompt_template: String,
    pub rules: Vec<Rule>,
}

impl Config {
    /// Checks `settings.lines`, then every rule in file order.
    ///
    /// # Errors
    ///
    /// The first failed check, with the key path at fault.
    pub fn check(&self) -> Result<(), CheckFailure> {
        if !self.settings.lines.is_ordered() {
            return Err(CheckFailure::LinesMinAboveMax {
                key: KeyPath::root().key("settings").key("lines").key("min"),
            });
        }
        self.rules.iter().try_for_each(Rule::check)
    }

    /// The rule ids in file order.
    #[must_use]
    pub fn rule_ids(&self) -> Vec<String> {
        self.rules.iter().map(|rule| rule.id.clone()).collect()
    }
}

#[cfg(test)]
#[path = "config_test.rs"]
mod config_test;
