/// One sample of code of a rule, with the answer the model should give.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RuleExample {
    /// The verdict as the settings file writes it: `violation` or `ok`.
    pub verdict: String,
    pub code: String,
    pub quote: Option<String>,
    pub reason: Option<String>,
}
