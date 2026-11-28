use sha2::{Digest, Sha256};

const HEX: &[u8; 16] = b"0123456789abcdef";

/// The result-cache key of a pair: SHA-256, in hex, over the full prompt, the
/// model, the temperature text and the number of votes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CacheKey(String);

impl CacheKey {
    /// Hashes the parts, each one prefixed with its length so that no two
    /// splits of the same bytes give the same key.
    #[must_use]
    pub fn new(prompt: &str, model: &str, temperature: &str, votes: u32) -> Self {
        let mut hasher = Sha256::new();
        for part in [prompt, model, temperature, &votes.to_string()] {
            hasher.update((part.len() as u64).to_le_bytes());
            hasher.update(part.as_bytes());
        }
        let digest = hasher.finalize();
        let mut text = String::with_capacity(64);
        for byte in &digest {
            text.push(char::from(HEX[usize::from(byte >> 4)]));
            text.push(char::from(HEX[usize::from(byte & 0x0f)]));
        }
        Self(text)
    }

    /// Wraps a key read back from a store.
    #[must_use]
    pub fn from_hex(text: String) -> Self {
        Self(text)
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "cache_key_test.rs"]
mod cache_key_test;
