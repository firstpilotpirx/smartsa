use std::collections::BTreeMap;
use std::path::PathBuf;

use super::chosen_mode::ChosenMode;
use super::named_setting::NamedSetting;

/// One parsed run: what to check and how.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each bool is one independent command-line switch"
)]
pub struct RunCommand {
    /// The check mode; `None` checks the branch against `settings.base`.
    pub mode: Option<ChosenMode>,
    /// The settings file the config option names.
    pub config: Option<String>,
    /// Named settings options, in order.
    pub settings: Vec<NamedSetting>,
    /// Each generic set option, `<path>=<value>`, in order.
    pub sets: Vec<String>,
    /// The `--skip-rule` ids and prefixes; `--rule` is a named setting.
    pub skip_rules: Vec<String>,
    pub print_config: bool,
    pub dry_run: bool,
    pub quiet: bool,
    pub verbose: bool,
    /// The folder the run starts in.
    pub cwd: PathBuf,
    /// The environment of the run.
    pub env: BTreeMap<String, String>,
    /// The diff text read from standard input, in the stdin mode only.
    pub stdin: String,
    /// Whether the standard output is a terminal, for the report's colour.
    pub stdout_is_terminal: bool,
    /// Whether the error stream is a terminal, for the progress bar.
    pub stderr_is_terminal: bool,
}
