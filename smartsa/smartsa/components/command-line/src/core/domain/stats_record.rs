/// One stats record: a piece and a turned-on rule whose scope and language
/// fit it, with the detector result and the model's answer, and the facts of
/// the run that kept it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StatsRecord {
    /// The run's start time, RFC 3339 in UTC.
    pub time: String,
    /// The smartsa version.
    pub version: String,
    /// The commit at the top of the checked change; `None` for a diff file
    /// or standard input.
    pub commit: Option<String>,
    /// The mode text of the report header.
    pub mode: String,
    pub model: String,
    /// The piece's file.
    pub file: String,
    /// The piece's name.
    pub piece: String,
    pub scope: String,
    pub language: String,
    pub first_line: u32,
    pub last_line: u32,
    pub rule: String,
    /// `asked`, `no_pair` or the first detector that turned the rule away.
    pub result: String,
    /// `violation`, `ok` or `failed`; `None` when the pair was not asked.
    pub answer: Option<String>,
    pub cached: bool,
    /// The call time in milliseconds; `None` when not asked or cached.
    pub ms: Option<u64>,
}
