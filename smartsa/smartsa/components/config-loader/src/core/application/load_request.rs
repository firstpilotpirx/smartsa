use std::collections::BTreeMap;
use std::path::PathBuf;

use super::flag_entry::FlagEntry;

/// Everything the layers read: the folder, the environment snapshot and the
/// flags of one run.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LoadRequest {
    /// The folder the run started in.
    pub cwd: PathBuf,
    /// The `-c`/`--config` value, as given.
    pub config_flag: Option<String>,
    /// The environment of the run.
    pub env: BTreeMap<String, String>,
    /// Named flags in command-line order.
    pub flags: Vec<FlagEntry>,
    /// Each `--set <path>=<value>` in order.
    pub sets: Vec<String>,
    /// The `--skip-rule` ids and prefixes; `--rule` is a named flag of
    /// `settings.rules`.
    pub skip_rules: Vec<String>,
}
