/// The lower and upper number of lines of a piece, inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LineLimit {
    pub min: u32,
    pub max: u32,
}
