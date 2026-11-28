use super::severity::Severity;

/// What a piece of report text is; a writer picks its look from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Text with no look of its own.
    Plain,
    HeaderName,
    Path,
    Position,
    Severity(Severity),
    RuleId,
    Quote,
    Reason,
    Dim,
    Ok,
    ExitFail,
    ExitPass,
}

/// A piece of report text and its role.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub role: Role,
}

impl Span {
    #[must_use]
    pub fn new(text: impl Into<String>, role: Role) -> Self {
        Self {
            text: text.into(),
            role,
        }
    }
}
