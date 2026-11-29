use std::path::Path;

use diff_reader::DiffGateway;

use crate::core::application::pair_files::PairFiles;
use crate::core::domain::mode::Mode;

/// Pair files read from the working tree through Diff reader's gateway.
pub struct GatewayPairFiles {
    gateway: DiffGateway,
}

impl GatewayPairFiles {
    #[must_use]
    pub fn new(gateway: DiffGateway) -> Self {
        Self { gateway }
    }
}

impl PairFiles for GatewayPairFiles {
    fn read(&self, cwd: &Path, mode: &Mode, path: &str) -> Option<String> {
        let git = !matches!(mode, Mode::DiffFile { .. } | Mode::Stdin);
        self.gateway.worktree_file(cwd, path, git)
    }
}
