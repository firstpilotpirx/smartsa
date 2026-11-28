/// The progress of the checks while the model is asked, one step per
/// finished rule and piece pair. A secondary adapter draws it.
pub trait Progress {
    /// The checks start: `total` pairs to ask.
    fn start(&mut self, total: u64);
    /// One pair finished; `rule` and `file` are the pair's.
    fn step(&mut self, rule: &str, file: &str);
    /// The checks ended: the progress leaves no trace.
    fn finish(&mut self);
}
