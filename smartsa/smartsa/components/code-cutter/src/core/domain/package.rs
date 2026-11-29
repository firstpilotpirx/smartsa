use super::language::Language;

/// The package of a file read from its path alone: the Rust module path, the
/// Python module or the TypeScript path, empty for a config language; `None`
/// for a language whose package the file's text declares (Java, Go).
#[must_use]
pub fn package_from_path(language: Language, path: &str) -> Option<String> {
    match language {
        Language::Java | Language::Go => None,
        Language::Toml
        | Language::Yaml
        | Language::Json
        | Language::Xml
        | Language::Gradle
        | Language::GoMod
        | Language::Dockerfile
        | Language::Sql => Some(String::new()),
        Language::Rust => Some(rust_module(path)),
        Language::Python => Some(python_module(path)),
        Language::TypeScript | Language::Tsx => Some(
            path.rsplit_once('.')
                .map_or(path, |(stem, _)| stem)
                .to_owned(),
        ),
    }
}

/// The segments after the last `src/`, `.rs` dropped, a last `mod`, `lib` or
/// `main` dropped, joined by `::`; `crate` when nothing is left.
fn rust_module(path: &str) -> String {
    let below = path
        .rfind("src/")
        .filter(|at| *at == 0 || path[..*at].ends_with('/'))
        .map_or(path, |at| &path[at + "src/".len()..]);
    let below = below.strip_suffix(".rs").unwrap_or(below);
    let mut segments: Vec<&str> = below.split('/').filter(|s| !s.is_empty()).collect();
    if matches!(segments.last(), Some(&("mod" | "lib" | "main"))) {
        segments.pop();
    }
    if segments.is_empty() {
        "crate".to_owned()
    } else {
        segments.join("::")
    }
}

/// A leading `src/` dropped, `.py` dropped, a last `__init__` dropped, joined
/// by `.`.
fn python_module(path: &str) -> String {
    let below = path.strip_prefix("src/").unwrap_or(path);
    let below = below.strip_suffix(".py").unwrap_or(below);
    let mut segments: Vec<&str> = below.split('/').filter(|s| !s.is_empty()).collect();
    if segments.last() == Some(&"__init__") {
        segments.pop();
    }
    segments.join(".")
}

#[cfg(test)]
#[path = "package_test.rs"]
mod package_test;
