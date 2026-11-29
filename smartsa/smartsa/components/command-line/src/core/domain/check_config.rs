use std::path::PathBuf;

/// The merged settings a check reads: the model server, the cache, the
/// prompt template and the changed-line rule.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CheckConfig {
    pub llm_url: String,
    pub model: String,
    /// The temperature as written (`0`, `0.2`).
    pub temperature: String,
    /// The environment variable that holds the API key.
    pub api_key_env: String,
    pub timeout_seconds: u32,
    pub retries: u32,
    pub parallel: u32,
    pub cache: bool,
    /// The cache folder as written, relative to the working folder.
    pub cache_dir: PathBuf,
    pub prompt_template: String,
    /// The template of a change piece's prompt.
    pub change_prompt_template: String,
    /// The prompt template of a two-file rule's pair.
    pub pair_prompt_template: String,
    pub only_changed_lines: bool,
    /// `settings.fail_on` as written: `error`, `warning`, `hint`, `never`.
    pub fail_on: String,
    /// `settings.color` as written: `auto`, `always`, `never`.
    pub color: String,
    /// `settings.stats`: whether a check run keeps its stats records.
    pub stats: bool,
    /// The stats folder as written, relative to the working folder.
    pub stats_dir: PathBuf,
}
