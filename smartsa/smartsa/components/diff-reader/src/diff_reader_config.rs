use crate::adapters::primary::diff::gateway::diff_gateway::DiffGateway;
use crate::adapters::secondary::git::command::git_diff_source::GitDiffSource;
use crate::adapters::secondary::git::command::git_text_source::GitTextSource;
use crate::adapters::secondary::patch::file::patch_diff_source::PatchDiffSource;
use crate::core::application::read_changes::ReadChanges;

/// Wires the git and patch sources into the use case and its gateway.
pub struct DiffReaderConfig;

impl DiffReaderConfig {
    /// The gateway that reads git through the `git` command and a ready diff
    /// from a file or the standard input text.
    #[must_use]
    pub fn gateway() -> DiffGateway {
        DiffGateway::new(ReadChanges::new(
            Box::new(GitDiffSource::new()),
            Box::new(PatchDiffSource::new()),
            Box::new(GitTextSource::new()),
        ))
    }
}
