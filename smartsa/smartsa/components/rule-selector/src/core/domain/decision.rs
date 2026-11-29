use super::detector_result::DetectorResult;

/// One piece, one rule that applies to it (scope and language) and the
/// detector result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    /// The piece's position in the input.
    pub piece: usize,
    pub rule_id: String,
    pub result: DetectorResult,
}
