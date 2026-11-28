use std::fmt;

/// Why the result cache cannot be used; the run goes on without it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheOpenError {
    /// The file or its folder cannot be opened, or holds no valid cache.
    Broken { reason: String },
    /// The file holds a migration this smartsa does not know.
    Newer,
}

impl fmt::Display for CacheOpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Broken { reason } => write!(f, "cannot be used ({reason})"),
            Self::Newer => f.write_str("was written by a newer smartsa"),
        }
    }
}
