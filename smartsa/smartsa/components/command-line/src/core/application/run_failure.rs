/// Why a run failed and what to do about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunFailure {
    /// What went wrong, the text after `error: `.
    pub text: String,
    /// What to do, the text after `hint: `.
    pub hint: String,
}
