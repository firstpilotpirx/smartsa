/// One piece, one rule that applies to it, and why it was or was not asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionView {
    /// The piece's index in the slice given to `explain`.
    pub piece: usize,
    pub rule_id: String,
    /// `asked`, or the first detector that turned the rule away: `message`,
    /// `paths`, `size`, `name_regex`, `body_regex` or `skip_if_regex`.
    pub result: String,
}
