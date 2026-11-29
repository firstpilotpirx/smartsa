/// Why a turned-on rule whose scope and language fit a piece was asked or
/// not: `asked`, `no_pair` or the first detector that turned it away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    /// The index of the piece in the run's piece list.
    pub piece: usize,
    pub rule_id: String,
    pub result: String,
}

impl Decision {
    /// The result of a pair the model was asked about.
    pub const ASKED: &'static str = "asked";
    /// The result of a two-file pair whose pair piece was not found.
    pub const NO_PAIR: &'static str = "no_pair";
}
