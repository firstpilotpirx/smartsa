use super::piece_input::PieceInput;
use super::rule_input::RuleInput;

/// One piece of code and one rule to check it against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckPair {
    pub piece: PieceInput,
    pub rule: RuleInput,
    /// The second piece of a two-file rule, such as the method a test
    /// tests; `None` for a one-piece rule.
    pub pair: Option<PieceInput>,
}
