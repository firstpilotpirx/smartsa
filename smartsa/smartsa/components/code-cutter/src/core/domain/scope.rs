/// The size of a piece of code; the order is the listing order in a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scope {
    Diff,
    Method,
    /// A changed method with its code before the change.
    Change,
    Class,
    /// A changed class with its code before the change.
    ClassChange,
    File,
    /// The declarations of the code files of one folder and language.
    Package,
}

impl Scope {
    /// The scope as the settings file names it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Diff => "diff",
            Self::Method => "method",
            Self::Change => "change",
            Self::Class => "class",
            Self::ClassChange => "class_change",
            Self::File => "file",
            Self::Package => "package",
        }
    }
}

#[cfg(test)]
#[path = "scope_test.rs"]
mod scope_test;
