/// The scope of a piece of code, in listing order: diff, method, class, file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scope {
    Diff,
    Method,
    Class,
    File,
}

impl Scope {
    /// The scope of its settings text (`diff`, `method`, `class`, `file`).
    #[must_use]
    pub fn from_text(text: &str) -> Option<Self> {
        match text {
            "diff" => Some(Self::Diff),
            "method" => Some(Self::Method),
            "class" => Some(Self::Class),
            "file" => Some(Self::File),
            _ => None,
        }
    }

    /// The settings text of the scope.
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
