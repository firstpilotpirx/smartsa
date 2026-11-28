use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::text_source::TextSource;

/// Reads the settings file from the disk.
#[derive(Debug, Default)]
pub struct FsTextSource;

impl FsTextSource {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl TextSource for FsTextSource {
    fn read(&self, path: &Path) -> Result<Option<String>, String> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }
}
