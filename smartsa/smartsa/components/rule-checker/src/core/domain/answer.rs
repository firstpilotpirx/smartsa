/// One read answer of the model for a pair.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Answer {
    pub violation: bool,
    /// The file line, as the model named it.
    pub line: Option<u32>,
    pub quote: Option<String>,
    pub reason: Option<String>,
    /// The piece of a two-file pair the quote is from: 1 the main piece, 2
    /// the pair piece; `None` reads as 1.
    pub piece: Option<u32>,
}
