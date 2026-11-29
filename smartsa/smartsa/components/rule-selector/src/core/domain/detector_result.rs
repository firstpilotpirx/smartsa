/// Why a rule that applies to a piece was or was not asked about it: `Asked`
/// when every detector passes, else the first detector that turned it away.
///
/// The variants after `Asked` are in the order the detectors run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectorResult {
    Asked,
    Message,
    Paths,
    Size,
    NameRegex,
    BodyRegex,
    SkipIfRegex,
}

impl DetectorResult {
    /// The name a stats record holds.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Asked => "asked",
            Self::Message => "message",
            Self::Paths => "paths",
            Self::Size => "size",
            Self::NameRegex => "name_regex",
            Self::BodyRegex => "body_regex",
            Self::SkipIfRegex => "skip_if_regex",
        }
    }
}

#[cfg(test)]
#[path = "detector_result_test.rs"]
mod detector_result_test;
