/// One read answer of the model for a pair.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Answer {
    pub violation: bool,
    /// The line inside the piece, 1-based, as the model named it.
    pub line: Option<u32>,
    pub quote: Option<String>,
    pub reason: Option<String>,
}
