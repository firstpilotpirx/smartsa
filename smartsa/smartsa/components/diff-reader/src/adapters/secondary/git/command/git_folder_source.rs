use std::path::Path;

use super::git_command;
use crate::core::application::folder_source::FolderSource;
use crate::core::domain::diff_failure::DiffFailure;

/// The files under a folder that git does not ignore, tracked or not, read
/// by `git ls-files --cached --others --exclude-standard`; a tracked file
/// gone from the disk is left out.
#[derive(Debug, Default)]
pub struct GitFolderSource;

impl GitFolderSource {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl FolderSource for GitFolderSource {
    fn files(&self, root: &Path, folder: &str) -> Result<Vec<String>, DiffFailure> {
        let spec = if folder.is_empty() { "." } else { folder };
        let output = git_command::text(
            root,
            &[
                "ls-files",
                "--cached",
                "--others",
                "--exclude-standard",
                "-z",
                "--",
                spec,
            ],
        )?;
        Ok(output
            .split('\0')
            .filter(|path| !path.is_empty() && root.join(path).is_file())
            .map(str::to_owned)
            .collect())
    }
}
