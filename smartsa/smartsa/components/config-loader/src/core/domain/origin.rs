use std::fmt;

/// The layer a settings value came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// The built-in default.
    Default,
    /// The settings file, by the path as the user gave it.
    File(String),
    /// An environment variable, by its name.
    Env(String),
    /// A command-line flag, by its long name with the dashes.
    Flag(String),
    /// A rule file built into the binary, by its file name (`N01.yaml`).
    BuiltInRule(String),
    /// A rule file under a rule path, by the rule path as the user wrote it
    /// joined with the file's path inside it.
    RuleFile(String),
}

impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Default => f.write_str("default"),
            Self::File(path) | Self::RuleFile(path) => f.write_str(path),
            Self::Env(var) => write!(f, "env {var}"),
            Self::Flag(flag) => write!(f, "flag {flag}"),
            Self::BuiltInRule(name) => write!(f, "built-in {name}"),
        }
    }
}

#[cfg(test)]
#[path = "origin_test.rs"]
mod origin_test;
