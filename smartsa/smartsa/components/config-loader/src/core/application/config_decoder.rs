use super::decode_error::DecodeError;
use crate::core::domain::config::Config;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::rule::Rule;
use crate::core::domain::value::Value;

/// Turns the merged settings tree into the domain `Config` and each rule
/// file's tree into a `Rule`.
#[cfg_attr(test, mockall::automock)]
pub trait ConfigDecoder: Send + Sync {
    /// The settings and the prompt template; `rules` is left empty.
    ///
    /// # Errors
    ///
    /// A `DecodeError` with the key path at fault.
    fn decode(&self, tree: &Value) -> Result<Config, DecodeError>;

    /// One rule file's tree, its id included; error key paths are placed
    /// under `key` (`rules.<id>`).
    ///
    /// # Errors
    ///
    /// A `DecodeError` with the key path at fault.
    fn decode_rule(&self, key: &KeyPath, tree: &Value) -> Result<Rule, DecodeError>;
}
