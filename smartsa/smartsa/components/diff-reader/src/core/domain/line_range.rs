/// The lines a hunk marks as changed on its new side: `count` lines from
/// `start`, 1-based.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineRange {
    pub start: u32,
    pub count: u32,
}

impl LineRange {
    /// The range of a hunk's new side `+start,count`. A removal only
    /// (`count` 0) marks the line above the removed lines, `start`, or line 1
    /// when the removal is at the top of the file (`start` 0).
    #[must_use]
    pub fn from_hunk(start: u32, count: u32) -> Self {
        if count == 0 {
            Self {
                start: start.max(1),
                count: 1,
            }
        } else {
            Self { start, count }
        }
    }

    /// Every line of the range.
    pub fn lines(self) -> impl Iterator<Item = u32> {
        self.start..self.start.saturating_add(self.count)
    }
}

#[cfg(test)]
#[path = "line_range_test.rs"]
mod line_range_test;
