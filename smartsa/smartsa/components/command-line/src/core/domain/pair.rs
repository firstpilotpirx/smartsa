use super::pairing::Pairing;

/// A piece paired with a rule that fits it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pair {
    /// The index of the piece in the run's piece list.
    pub piece: usize,
    pub rule_id: String,
    pub rule_name: String,
    /// The model calls this pair costs.
    pub votes: u32,
    /// What pairing found for a two-file rule; `None` for a one-piece rule.
    pub pairing: Option<Pairing>,
    /// The rule is paired with the piece's short form, the whole piece being
    /// over the rule's size limit.
    pub short: bool,
}

impl Pair {
    /// Whether the pair is checked: a one-piece rule, or a two-file rule
    /// with its pair piece found.
    #[must_use]
    pub fn is_checked(&self) -> bool {
        !matches!(self.pairing, Some(Pairing::Missing(_)))
    }
}
