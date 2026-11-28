//! The text of a file, or none when the file is binary.

/// The text of `bytes`; `None` when they are not UTF-8 or hold a NUL byte.
#[must_use]
pub fn decode(bytes: Vec<u8>) -> Option<String> {
    if bytes.contains(&0) {
        return None;
    }
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
#[path = "file_text_test.rs"]
mod file_text_test;
