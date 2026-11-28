use super::entry::Entry;
use super::print::print_merged;
use crate::core::domain::config::Config;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::origin::Origin;
use crate::core::domain::secret::Secret;

/// The merged settings: the decoded config, every leaf with its layer, and
/// the API key from the environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded {
    pub config: Config,
    /// The merged leaves in merge order, each with the layer that won.
    pub entries: Vec<Entry>,
    pub api_key: Option<Secret>,
    /// The variable `settings.llm_api_key_env` names.
    pub api_key_var: String,
}

impl Loaded {
    /// The layer the value at `key` came from.
    #[must_use]
    pub fn origin_of(&self, key: &KeyPath) -> Option<&Origin> {
        self.entries
            .iter()
            .find(|entry| entry.key == *key)
            .map(|entry| &entry.origin)
    }

    /// The merged view of `--print-config`, the mode line first.
    #[must_use]
    pub fn print(&self, mode_line: &str, mode_origin: &str) -> String {
        print_merged(
            mode_line,
            mode_origin,
            &self.entries,
            &self.api_key_var,
            self.api_key.is_some(),
        )
    }
}

#[cfg(test)]
#[path = "loaded_test.rs"]
mod loaded_test;
