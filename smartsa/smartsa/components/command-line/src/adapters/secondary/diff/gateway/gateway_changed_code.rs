use std::path::{Path, PathBuf};

use diff_reader::{ChangedFileView, DiffError, DiffGateway, DiffModeSpec, DiffRequest};

use crate::core::application::changed_code::ChangedCode;
use crate::core::application::run_failure::RunFailure;
use crate::core::domain::changed_file::{ChangedFile, ChangedFiles};
use crate::core::domain::mode::Mode;

/// Changed code that calls Diff reader's primary diff gateway.
pub struct GatewayChangedCode {
    gateway: DiffGateway,
}

impl GatewayChangedCode {
    #[must_use]
    pub fn new(gateway: DiffGateway) -> Self {
        Self { gateway }
    }
}

impl ChangedCode for GatewayChangedCode {
    fn read(
        &self,
        cwd: &Path,
        mode: &Mode,
        stdin: &str,
        exclude_paths: &[String],
    ) -> Result<ChangedFiles, RunFailure> {
        let request = DiffRequest {
            cwd: cwd.to_path_buf(),
            mode: mode_spec(mode, stdin),
            exclude_paths: exclude_paths.to_vec(),
        };
        self.gateway
            .read(&request)
            .map(|changes| ChangedFiles {
                files: changes.files.into_iter().map(changed_file).collect(),
                deleted: changes.deleted,
            })
            .map_err(|error| failure(&error))
    }

    fn top_commit(&self, cwd: &Path, mode: &Mode) -> Option<String> {
        self.gateway.top_commit(cwd, &mode_spec(mode, ""))
    }
}

/// The diff reader's mode of a command-line mode; `stdin` is the stdin diff.
fn mode_spec(mode: &Mode, stdin: &str) -> DiffModeSpec {
    match mode {
        Mode::Base { base } => DiffModeSpec::Branch { base: base.clone() },
        Mode::Range { from, to } => DiffModeSpec::Range {
            from: from.clone(),
            to: to.clone(),
        },
        Mode::Uncommitted => DiffModeSpec::Uncommitted,
        Mode::Staged => DiffModeSpec::Staged,
        Mode::Unstaged => DiffModeSpec::Unstaged,
        Mode::LastCommit => DiffModeSpec::LastCommit,
        Mode::DiffFile { path } => DiffModeSpec::DiffFile(PathBuf::from(path)),
        Mode::Stdin => DiffModeSpec::Stdin(stdin.to_owned()),
        Mode::All => DiffModeSpec::AllFiles,
    }
}

fn changed_file(view: ChangedFileView) -> ChangedFile {
    ChangedFile {
        path: view.path,
        text: view.text,
        changed_lines: view.changed_lines,
        whole_file: view.whole_file,
        before_text: view.before_text,
        message: view.message,
        old_path: view.old_path,
    }
}

fn failure(error: &DiffError) -> RunFailure {
    RunFailure {
        text: error.text().to_owned(),
        hint: error.hint().to_owned(),
    }
}
