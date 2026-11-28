/// A violation that held up, at a line and column of a file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Finding {
    pub path: String,
    pub line: u32,
    pub column: u32,
    /// `error`, `warning` or `hint`.
    pub severity: String,
    pub rule_id: String,
    pub rule_name: String,
    pub quote: String,
    pub reason: String,
}
