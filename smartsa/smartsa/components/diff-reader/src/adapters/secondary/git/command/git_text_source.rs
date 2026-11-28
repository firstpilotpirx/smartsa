use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::git_command;
use crate::core::application::text_source::TextSource;
use crate::core::domain::diff_failure::DiffFailure;
use crate::core::domain::revision::Revision;

/// File text at a revision: `git show` for a commit or the index, the disk
/// for the working tree.
#[derive(Debug, Default)]
pub struct GitTextSource;

impl GitTextSource {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

/// `git show <object>`; `None` when the path is not in that revision.
fn show(root: &Path, object: &str) -> Result<Option<Vec<u8>>, DiffFailure> {
    let output = git_command::run(root, &["show", object])?;
    if output.success {
        return Ok(Some(output.stdout));
    }
    let missing = ["does not exist", "exists on disk, but not in"]
        .iter()
        .any(|marker| output.stderr.contains(marker));
    if missing {
        Ok(None)
    } else {
        Err(DiffFailure::git_failed(
            &format!("show {object}"),
            &output.stderr,
        ))
    }
}

fn disk(root: &Path, path: &str) -> Result<Option<Vec<u8>>, DiffFailure> {
    match fs::read(root.join(path)) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(DiffFailure::git_failed(
            &format!("read {path}"),
            &error.to_string(),
        )),
    }
}

impl TextSource for GitTextSource {
    fn text(&self, revision: &Revision, path: &str) -> Result<Option<Vec<u8>>, DiffFailure> {
        match revision {
            Revision::Commit { root, commit } => show(root, &format!("{commit}:{path}")),
            Revision::Index { root } => show(root, &format!(":{path}")),
            Revision::WorkingTree { root } => disk(root, path),
        }
    }
}
