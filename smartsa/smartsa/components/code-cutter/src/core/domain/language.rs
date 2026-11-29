/// A language the cutter reads: a code language, which the cutter parses
/// (`Tsx` is TypeScript with JSX), or a config language, which it reads as
/// plain text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    Java,
    Go,
    Rust,
    Python,
    TypeScript,
    Tsx,
    Toml,
    Yaml,
    Json,
    Xml,
    Gradle,
    GoMod,
    Dockerfile,
    Sql,
}

impl Language {
    /// The language of `path`: by `.gradle.kts`, then by the last extension,
    /// then by the base name; `None` when none names a language.
    #[must_use]
    pub fn from_path(path: &str) -> Option<Self> {
        let name = path.rsplit('/').next().unwrap_or(path);
        if name.ends_with(".gradle.kts") {
            return Some(Self::Gradle);
        }
        name.rsplit_once('.')
            .and_then(|(_, extension)| Self::from_extension(extension))
            .or_else(|| Self::from_name(name))
    }

    fn from_extension(extension: &str) -> Option<Self> {
        match extension {
            "java" => Some(Self::Java),
            "go" => Some(Self::Go),
            "rs" => Some(Self::Rust),
            "py" => Some(Self::Python),
            "ts" | "mts" | "cts" => Some(Self::TypeScript),
            "tsx" => Some(Self::Tsx),
            "toml" => Some(Self::Toml),
            "yaml" | "yml" => Some(Self::Yaml),
            "json" => Some(Self::Json),
            "xml" => Some(Self::Xml),
            "gradle" => Some(Self::Gradle),
            "sql" => Some(Self::Sql),
            "dockerfile" => Some(Self::Dockerfile),
            _ => None,
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        match name {
            "Dockerfile" | "Containerfile" => Some(Self::Dockerfile),
            "go.mod" => Some(Self::GoMod),
            _ if name.starts_with("Dockerfile.") => Some(Self::Dockerfile),
            _ => None,
        }
    }

    /// The language id of the settings file.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Java => "java",
            Self::Go => "go",
            Self::Rust => "rust",
            Self::Python => "python",
            Self::TypeScript | Self::Tsx => "typescript",
            Self::Toml => "toml",
            Self::Yaml => "yaml",
            Self::Json => "json",
            Self::Xml => "xml",
            Self::Gradle => "gradle",
            Self::GoMod => "gomod",
            Self::Dockerfile => "dockerfile",
            Self::Sql => "sql",
        }
    }

    /// What joins the package, class and function names: `::` for Rust,
    /// `.` for the other languages.
    #[must_use]
    pub fn separator(self) -> &'static str {
        match self {
            Self::Rust => "::",
            _ => ".",
        }
    }

    /// Whether this is a config language, read with no grammar.
    #[must_use]
    pub fn is_config(self) -> bool {
        matches!(
            self,
            Self::Toml
                | Self::Yaml
                | Self::Json
                | Self::Xml
                | Self::Gradle
                | Self::GoMod
                | Self::Dockerfile
                | Self::Sql
        )
    }
}

#[cfg(test)]
#[path = "language_test.rs"]
mod language_test;
