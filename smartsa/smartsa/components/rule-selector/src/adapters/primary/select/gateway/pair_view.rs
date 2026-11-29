/// One piece and one rule that fits it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairView {
    /// The piece's index in the slice given to `select`.
    pub piece: usize,
    pub rule_id: String,
    pub rule_name: String,
    pub votes: u32,
    /// The rule is asked about the piece's short form.
    pub short: bool,
}
