use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::core::application::folder_source::FolderSource;
use crate::core::domain::diff_failure::DiffFailure;

/// The plain files directly in a folder on disk, with no git run.
#[derive(Debug, Default)]
pub struct DiskFolderSource;

impl DiskFolderSource {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl FolderSource for DiskFolderSource {
    fn files(&self, root: &Path, folder: &str) -> Result<Vec<String>, DiffFailure> {
        let entries = match fs::read_dir(root.join(folder)) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => {
                return Err(DiffFailure::git_failed(
                    &format!("list {folder}"),
                    &error.to_string(),
                ));
            }
        };
        Ok(entries
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
            .filter_map(|entry| entry.file_name().into_string().ok())
            .map(|name| {
                if folder.is_empty() {
                    name
                } else {
                    format!("{folder}/{name}")
                }
            })
            .collect())
    }
}
