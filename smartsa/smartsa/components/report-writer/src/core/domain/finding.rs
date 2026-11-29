use super::severity::Severity;

/// One finding of a finished check: where it is, how serious, which rule
/// found it, the quoted code, the model's reason and the place it stands in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub path: String,
    pub line: u32,
    pub column: u32,
    pub severity: Severity,
    pub rule_id: String,
    pub rule_name: String,
    pub quote: String,
    pub reason: String,
    /// The package, class and function the finding stands in, already
    /// joined by the language's separator; empty when the piece has none.
    pub place: String,
    /// The other piece of a two-file rule's pair; `None` for a one-piece rule.
    pub pair: Option<PairPlace>,
}

/// Where the other piece of a two-file finding's pair stands: its file,
/// first line and name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairPlace {
    pub path: String,
    pub line: u32,
    pub name: String,
}
