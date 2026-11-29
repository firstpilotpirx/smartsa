use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use crate::core::domain::check_pair::CheckPair;

/// How to reach the model server.
#[derive(Clone, PartialEq, Eq)]
pub struct LlmSettings {
    /// The base address of the OpenAI-compatible API, e.g. `http://localhost:11434/v1`.
    pub url: String,
    pub model: String,
    /// The temperature as written (`0`, `0.2`).
    pub temperature: String,
    /// Sent as the bearer token; never printed.
    pub api_key: Option<String>,
    /// The longest one call may wait.
    pub timeout: Duration,
    /// How many times a timed-out or failed call is tried again.
    pub retries: u32,
    /// How many calls may be open at once.
    pub parallel: usize,
}

impl fmt::Debug for LlmSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LlmSettings")
            .field("url", &self.url)
            .field("model", &self.model)
            .field("temperature", &self.temperature)
            .field("api_key", &self.api_key.as_ref().map(|_| "<hidden>"))
            .field("timeout", &self.timeout)
            .field("retries", &self.retries)
            .field("parallel", &self.parallel)
            .finish()
    }
}

/// Where the result cache lives and whether it is used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheSettings {
    pub enabled: bool,
    /// The folder of `verdicts.sqlite`, relative to the working folder.
    pub dir: PathBuf,
}

/// Everything one check needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckRequest {
    pub llm: LlmSettings,
    pub cache: CacheSettings,
    /// The shared prompt template.
    pub template: String,
    /// The change prompt template, for change pieces.
    pub change_template: String,
    /// The pair prompt template, for a pair of a two-file rule.
    pub pair_template: String,
    pub only_changed_lines: bool,
    pub pairs: Vec<CheckPair>,
}
