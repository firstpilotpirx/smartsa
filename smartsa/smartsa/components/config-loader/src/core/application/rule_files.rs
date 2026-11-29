use std::path::Path;

use super::rule_file::RuleFile;
use crate::core::domain::config_error::ConfigError;

/// A source of rule files: the set built into the binary, or the folders and
/// files the rule paths name.
#[cfg_attr(test, mockall::automock)]
pub trait RuleFiles: Send + Sync {
    /// The rule files of this source in a stable order; `cwd` is the folder
    /// of the run, `rule_paths` the paths as the settings give them.
    ///
    /// # Errors
    ///
    /// A `ConfigError` naming the rule file or rule path at fault.
    fn files(&self, cwd: &Path, rule_paths: &[String]) -> Result<Vec<RuleFile>, ConfigError>;
}
