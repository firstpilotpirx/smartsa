/// The lower and upper number of lines of a piece of code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineLimit {
    pub min: u32,
    pub max: u32,
}

impl LineLimit {
    /// Whether `min` is at most `max`.
    #[must_use]
    pub fn is_ordered(self) -> bool {
        self.min <= self.max
    }
}

#[cfg(test)]
#[path = "line_limit_test.rs"]
mod line_limit_test;
