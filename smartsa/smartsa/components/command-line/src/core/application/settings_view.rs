/// The merged settings, as the command line needs them.
#[cfg_attr(test, mockall::automock)]
pub trait SettingsView {
    /// The base branch and the layer it came from, e.g. `env SMARTSA_BASE`.
    fn base(&self) -> (String, String);

    /// The merged-settings view, starting with the mode line.
    fn print(&self, mode_line: &str, mode_origin: &str) -> String;
}
