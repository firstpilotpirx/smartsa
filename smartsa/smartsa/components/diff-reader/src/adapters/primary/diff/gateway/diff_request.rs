use std::path::PathBuf;

use super::diff_mode_spec::DiffModeSpec;

/// What to read: the folder the run starts in, the mode and the merged
/// exclude globs (`settings.exclude_paths` and `--exclude`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffRequest {
    pub cwd: PathBuf,
    pub mode: DiffModeSpec,
    pub exclude_paths: Vec<String>,
}
