use super::decode_error::DecodeError;
use crate::core::domain::config::Config;
use crate::core::domain::value::Value;

/// Turns the merged settings tree into the domain `Config`.
#[cfg_attr(test, mockall::automock)]
pub trait ConfigDecoder: Send + Sync {
    /// # Errors
    ///
    /// A `DecodeError` with the key path at fault.
    fn decode(&self, tree: &Value) -> Result<Config, DecodeError>;
}
