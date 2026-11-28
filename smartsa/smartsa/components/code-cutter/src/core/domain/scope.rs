/// The size of a piece of code; the order is the listing order in a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scope {
    Diff,
    Method,
    Class,
    File,
}

impl Scope {
    /// The scope as the settings file names it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Diff => "diff",
            Self::Method => "method",
            Self::Class => "class",
            Self::File => "file",
        }
    }
}

#[cfg(test)]
#[path = "scope_test.rs"]
mod scope_test;
