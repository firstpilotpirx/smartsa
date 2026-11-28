use crate::core::domain::key_path::KeyPath;
use crate::core::domain::origin::Origin;
use crate::core::domain::value::Value;

/// One leaf value a layer gives, with its key path and layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub key: KeyPath,
    pub value: Value,
    pub origin: Origin,
}
