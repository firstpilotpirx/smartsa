/// A size limit in lines, both ends inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineLimitSpec {
    pub min: u32,
    pub max: u32,
}
