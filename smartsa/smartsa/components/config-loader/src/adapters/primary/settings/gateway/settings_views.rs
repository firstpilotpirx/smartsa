use std::path::PathBuf;

/// The model server settings, as another component reads them. The API key
/// itself is not here: only the name of the variable that holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlmView {
    pub url: String,
    pub model: String,
    /// The temperature as written (`0`, `0.2`).
    pub temperature: String,
    /// The environment variable that holds the API key.
    pub api_key_env: String,
    pub timeout_seconds: u32,
    pub retries: u32,
    pub parallel: u32,
}

/// The result cache settings, as another component reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheView {
    pub enabled: bool,
    pub dir: PathBuf,
}

/// The run stats settings, as another component reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatsView {
    pub enabled: bool,
    /// The folder of the monthly stats files, as written.
    pub dir: PathBuf,
}
