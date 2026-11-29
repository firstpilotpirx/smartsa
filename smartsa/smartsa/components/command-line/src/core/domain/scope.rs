/// The scope of a piece of code, in listing order: diff, method, change,
/// class, class change, file, package.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scope {
    Diff,
    Method,
    Change,
    Class,
    ClassChange,
    File,
    Package,
}

impl Scope {
    /// The scope of its settings text (`diff`, `method`, `change`, `class`,
    /// `class_change`, `file`, `package`).
    #[must_use]
    pub fn from_text(text: &str) -> Option<Self> {
        match text {
            "diff" => Some(Self::Diff),
            "method" => Some(Self::Method),
            "change" => Some(Self::Change),
            "class" => Some(Self::Class),
            "class_change" => Some(Self::ClassChange),
            "file" => Some(Self::File),
            "package" => Some(Self::Package),
            _ => None,
        }
    }

    /// The settings text of the scope.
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
