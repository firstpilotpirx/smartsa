use crate::core::application::progress::Progress;

/// The progress of the checks, drawn on the error stream; the caller steps
/// it once per finished rule and piece pair.
pub struct ProgressHandle {
    progress: Box<dyn Progress>,
}

impl ProgressHandle {
    pub(crate) fn new(progress: Box<dyn Progress>) -> Self {
        Self { progress }
    }

    /// The checks start: `total` pairs to ask.
    pub fn start(&mut self, total: u64) {
        self.progress.start(total);
    }

    /// One pair finished.
    pub fn step(&mut self, rule: &str, file: &str) {
        self.progress.step(rule, file);
    }

    /// The checks ended: the bar is cleared.
    pub fn finish(&mut self) {
        self.progress.finish();
    }
}
