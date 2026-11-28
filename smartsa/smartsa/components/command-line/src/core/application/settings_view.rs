use crate::core::domain::check_config::CheckConfig;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::rule_filter::RuleFilter;

/// The merged settings, as the command line needs them.
#[cfg_attr(test, mockall::automock)]
pub trait SettingsView {
    /// The base branch and the layer it came from, e.g. `env SMARTSA_BASE`.
    fn base(&self) -> (String, String);

    /// The merged-settings view, starting with the mode line.
    fn print(&self, mode_line: &str, mode_origin: &str) -> String;

    /// `settings.exclude_paths`: globs of files no mode checks.
    fn exclude_paths(&self) -> Vec<String>;

    /// `settings.lines`: the shared size limit of a piece.
    fn lines(&self) -> LineLimit;

    /// Every rule, in file order.
    fn rules(&self) -> Vec<RuleFilter>;

    /// What a check and its report read: the model server, the cache, the
    /// prompt template, the failure level and the colour.
    fn check_config(&self) -> CheckConfig;
}
