/// Which form of a piece a rule is asked about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceForm {
    /// The piece's whole text.
    Full,
    /// The short form of a class or class change piece: its declaration
    /// line and the first line of each direct member.
    Short,
}
