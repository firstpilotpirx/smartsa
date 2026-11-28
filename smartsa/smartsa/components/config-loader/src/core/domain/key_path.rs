use std::fmt;

/// The path of one value in the settings tree: `settings.lines.max`,
/// `rules.N01.enabled`, `rules.N01.language_sets[0].paths`.
///
/// A segment is a map key, or a list index written `[i]`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct KeyPath {
    segments: Vec<String>,
}

impl KeyPath {
    /// The empty path: the root of the tree.
    #[must_use]
    pub fn root() -> Self {
        Self::default()
    }

    /// Parses a dotted path with `[i]` indexes; `None` when a segment is empty
    /// or an index is not a number.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut path = Self::root();
        for part in text.split('.') {
            let (name, indexes) = part
                .split_once('[')
                .map_or((part, ""), |(n, rest)| (n, rest));
            if name.is_empty() {
                return None;
            }
            path = path.key(name);
            if !indexes.is_empty() {
                let inner = indexes.strip_suffix(']')?;
                for index in inner.split("][") {
                    path = path.index(index.parse().ok()?);
                }
            }
        }
        Some(path)
    }

    /// This path with one map key added.
    #[must_use]
    pub fn key(&self, name: &str) -> Self {
        let mut segments = self.segments.clone();
        segments.push(name.to_owned());
        Self { segments }
    }

    /// This path with one list index added.
    #[must_use]
    pub fn index(&self, position: usize) -> Self {
        let mut segments = self.segments.clone();
        segments.push(format!("[{position}]"));
        Self { segments }
    }

    /// The segments, an index as `[i]`.
    #[must_use]
    pub fn segments(&self) -> &[String] {
        &self.segments
    }

    /// The path one level up; `None` for the root.
    #[must_use]
    pub fn parent(&self) -> Option<Self> {
        let (_, rest) = self.segments.split_last()?;
        Some(Self {
            segments: rest.to_vec(),
        })
    }

    /// Whether `prefix` is this path or one of its ancestors.
    #[must_use]
    pub fn starts_with(&self, prefix: &Self) -> bool {
        self.segments.starts_with(&prefix.segments)
    }
}

impl fmt::Display for KeyPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (position, segment) in self.segments.iter().enumerate() {
            if position > 0 && !segment.starts_with('[') {
                f.write_str(".")?;
            }
            f.write_str(segment)?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "key_path_test.rs"]
mod key_path_test;
