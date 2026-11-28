use std::path::Path;

/// Where the settings file text comes from: the disk, or memory in tests.
pub trait TextSource: Send + Sync {
    /// The text of the file; `Ok(None)` when there is no file at `path`.
    ///
    /// # Errors
    ///
    /// The reason when the file exists but cannot be read.
    fn read(&self, path: &Path) -> Result<Option<String>, String>;
}
