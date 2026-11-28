/// The lower and upper number of lines a piece may have, both inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineLimit {
    pub min: u32,
    pub max: u32,
}

impl LineLimit {
    /// Whether `lines` is within `min..=max`.
    #[must_use]
    pub fn holds(self, lines: u32) -> bool {
        (self.min..=self.max).contains(&lines)
    }
}

#[cfg(test)]
#[path = "line_limit_test.rs"]
mod line_limit_test;
