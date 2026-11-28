use crate::core::domain::key_path::KeyPath;

/// Why the merged tree does not decode, with the key path at fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// A key no setting has.
    Unknown { key: KeyPath },
    /// A required key is missing.
    Missing { key: KeyPath },
    /// A value of the wrong type or outside its allowed values.
    BadValue {
        key: KeyPath,
        value: String,
        allowed: Vec<String>,
    },
    /// Anything else the decoder refuses.
    Other { key: KeyPath, message: String },
}

impl DecodeError {
    /// The key path at fault.
    #[must_use]
    pub fn key(&self) -> &KeyPath {
        match self {
            Self::Unknown { key }
            | Self::Missing { key }
            | Self::BadValue { key, .. }
            | Self::Other { key, .. } => key,
        }
    }
}
