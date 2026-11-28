use super::entry::Entry;
use super::load_request::LoadRequest;
use crate::core::domain::config_error::ConfigError;

/// One settings layer: defaults, the file, the environment or the flags.
#[cfg_attr(test, mockall::automock)]
pub trait ConfigLayer: Send + Sync {
    /// The leaf values this layer sets; `below` is what the lower layers gave.
    ///
    /// # Errors
    ///
    /// A `ConfigError` naming the key at fault and this layer.
    fn entries(&self, request: &LoadRequest, below: &[Entry]) -> Result<Vec<Entry>, ConfigError>;
}
