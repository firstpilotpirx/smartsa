use super::load_request::LoadRequest;
use super::loaded::Loaded;
use crate::core::domain::config_error::ConfigError;

/// The load-settings use case, as the primary gateway sees it.
#[cfg_attr(test, mockall::automock)]
pub trait LoadConfig: Send + Sync {
    /// Merges the layers, decodes and checks the result.
    ///
    /// # Errors
    ///
    /// A `ConfigError` naming the key at fault and its layer.
    fn load(&self, request: &LoadRequest) -> Result<Loaded, ConfigError>;
}
