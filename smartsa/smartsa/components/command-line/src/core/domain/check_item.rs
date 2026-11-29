use super::piece::Piece;
use super::rule_example::RuleExample;
use super::rule_filter::RuleFilter;

/// One pair to ask the model about: the piece, its rule and the examples of
/// the rule's language set that holds the piece's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckItem {
    pub piece: Piece,
    pub rule: RuleFilter,
    pub examples: Vec<RuleExample>,
    /// The pair piece of a two-file rule; `None` for a one-piece rule.
    pub pair: Option<Piece>,
    /// The piece is asked in its short form.
    pub short: bool,
}
