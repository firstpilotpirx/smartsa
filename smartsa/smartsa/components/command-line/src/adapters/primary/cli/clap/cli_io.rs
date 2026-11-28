use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::PathBuf;

/// The process inputs and outputs a run uses, handed in so tests can fake them.
pub struct CliIo {
    /// The folder the run starts in.
    pub cwd: PathBuf,
    /// The environment of the run.
    pub env: BTreeMap<String, String>,
    pub stdin: Box<dyn Read>,
    pub stdout: Box<dyn Write>,
    pub stderr: Box<dyn Write>,
    /// Whether stderr is a terminal, for the colour choice.
    pub stderr_is_terminal: bool,
    /// Whether stdout is a terminal, for the colour of the dry run listing.
    pub stdout_is_terminal: bool,
}
