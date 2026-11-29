use std::path::Path;

use diff_reader::DiffGateway;

use crate::core::application::working_tree::WorkingTree;
use crate::core::domain::mode::Mode;

/// Working-tree files read and listed through Diff reader's gateway.
pub struct GatewayWorkingTree {
    gateway: DiffGateway,
}

impl GatewayWorkingTree {
    #[must_use]
    pub fn new(gateway: DiffGateway) -> Self {
        Self { gateway }
    }
}

/// A ready diff reads the folder of the run, every other mode the git top level.
fn needs_git(mode: &Mode) -> bool {
    !matches!(mode, Mode::DiffFile { .. } | Mode::Stdin)
}

impl WorkingTree for GatewayWorkingTree {
    fn read(&self, cwd: &Path, mode: &Mode, path: &str) -> Option<String> {
        self.gateway.worktree_file(cwd, path, needs_git(mode))
    }

    fn list(&self, cwd: &Path, mode: &Mode, folder: &str, exclude_paths: &[String]) -> Vec<String> {
        self.gateway
            .worktree_folder(cwd, folder, needs_git(mode))
            .into_iter()
            .filter(|path| !self.gateway.excluded(path, exclude_paths))
            .collect()
    }
}
