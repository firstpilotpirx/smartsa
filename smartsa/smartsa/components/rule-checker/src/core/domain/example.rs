/// The verdict an example shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Violation,
    Ok,
}

/// One example of a rule for the piece's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Example {
    pub verdict: Verdict,
    pub code: String,
    pub quote: Option<String>,
    pub reason: Option<String>,
}
