use super::rule_choice::RuleChoice;
use super::run_failure::RunFailure;
use crate::core::domain::decision::Decision;
use crate::core::domain::pair::Pair;
use crate::core::domain::piece::Piece;

/// Port: each piece paired with the rules that fit it.
#[cfg_attr(test, mockall::automock)]
pub trait RuleSelection {
    /// The pairs, in piece order, then rule file order.
    ///
    /// # Errors
    ///
    /// A rule's regex or glob that does not compile, naming the rule and key.
    fn select(&self, choice: &RuleChoice, pieces: &[Piece]) -> Result<Vec<Pair>, RunFailure>;

    /// Why each turned-on rule whose scope and language fit a piece was
    /// asked or not: `asked`, or the first detector that turned it away; in
    /// piece order, then rule file order.
    ///
    /// # Errors
    ///
    /// A rule's regex or glob that does not compile, naming the rule and key.
    fn explain(&self, choice: &RuleChoice, pieces: &[Piece])
    -> Result<Vec<Decision>, RunFailure>;
}
