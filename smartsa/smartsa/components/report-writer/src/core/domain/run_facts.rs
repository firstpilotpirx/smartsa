/// The facts of a run the report header names.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RunFacts {
    /// The smartsa version.
    pub version: String,
    /// The check mode, as `main...feat/login`.
    pub mode: String,
    /// The count of files checked.
    pub files: u64,
    /// The count of pieces cut from them.
    pub pieces: u64,
    /// The count of rules asked.
    pub rules: u64,
    /// The model id.
    pub model: String,
}
