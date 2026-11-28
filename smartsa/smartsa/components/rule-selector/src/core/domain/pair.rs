/// One piece and one rule that fits it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pair {
    /// The piece's position in the input.
    pub piece: usize,
    pub rule_id: String,
    pub rule_name: String,
    pub votes: u32,
}
