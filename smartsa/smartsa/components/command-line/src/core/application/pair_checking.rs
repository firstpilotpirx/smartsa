use std::path::PathBuf;
use std::time::Duration;

use super::run_failure::RunFailure;
use crate::core::domain::call_line::CallLine;
use crate::core::domain::check_config::CheckConfig;
use crate::core::domain::check_item::CheckItem;
use crate::core::domain::finding::Finding;

/// Everything one check needs.
#[derive(Clone, PartialEq, Eq)]
pub struct CheckInput {
    /// The folder the run starts in; the cache folder is relative to it.
    pub cwd: PathBuf,
    pub config: CheckConfig,
    /// The API key from the variable the settings name; never printed.
    pub api_key: Option<String>,
    pub items: Vec<CheckItem>,
}

impl std::fmt::Debug for CheckInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CheckInput")
            .field("cwd", &self.cwd)
            .field("config", &self.config)
            .field("api_key", &self.api_key.as_ref().map(|_| "<hidden>"))
            .field("items", &self.items)
            .finish()
    }
}

/// The result of a check.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CheckOutput {
    /// In pair order.
    pub findings: Vec<Finding>,
    /// Requests sent to the model, retries included.
    pub calls: u64,
    pub cache_hits: u64,
    pub unchecked: u64,
    /// In pair order.
    pub calls_made: Vec<CallLine>,
    /// Texts without the `warning:` prefix.
    pub warnings: Vec<String>,
    /// How long the check took.
    pub duration: Duration,
}

/// The port to the rule checker.
pub trait PairChecking {
    /// Asks the model about every item; `step` is called once per finished
    /// pair with its rule id and path.
    ///
    /// # Errors
    ///
    /// When the model server cannot be reached or does not serve the model.
    fn check(
        &self,
        input: &CheckInput,
        step: &mut dyn FnMut(&str, &str),
    ) -> Result<CheckOutput, RunFailure>;
}
