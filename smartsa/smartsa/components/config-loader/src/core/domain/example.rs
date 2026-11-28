use super::verdict::Verdict;

/// One sample of code for a rule, with the answer the model should give.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Example {
    pub verdict: Verdict,
    pub code: String,
    pub quote: Option<String>,
    pub reason: Option<String>,
}
