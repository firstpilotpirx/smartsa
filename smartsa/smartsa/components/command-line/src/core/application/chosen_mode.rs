use crate::core::domain::mode::Mode;

/// A check mode the user picked, with the option that picked it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChosenMode {
    pub mode: Mode,
    /// The option as typed, e.g. `--staged`.
    pub flag: String,
}
