/// A piece paired with a rule that fits it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pair {
    /// The index of the piece in the run's piece list.
    pub piece: usize,
    pub rule_id: String,
    pub rule_name: String,
    /// The model calls this pair costs.
    pub votes: u32,
}
