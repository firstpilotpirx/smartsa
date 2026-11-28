//! Domain purity: no file under a crate's `src/core/` reaches a framework, a
//! decoder, a colour library or the process (files, environment, child
//! processes). Shared by the `arch_test.rs` of every component crate.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const BANNED_CRATES: [&str; 5] = [
    "serde",
    "serde_path_to_error",
    "clap",
    "yaml_serde",
    "owo_colors",
];
const BANNED_STD_PATHS: [&str; 3] = ["std::fs", "std::env", "std::process"];

fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            rust_files(&path, found)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
    Ok(())
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn occurrences<'a>(text: &'a str, word: &'a str) -> impl Iterator<Item = (usize, usize)> + 'a {
    text.match_indices(word).filter_map(move |(start, _)| {
        let end = start + word.len();
        let before_ok = !text[..start].chars().next_back().is_some_and(is_ident_char);
        let after_ok = !text[end..].chars().next().is_some_and(is_ident_char);
        (before_ok && after_ok).then_some((start, end))
    })
}

fn banned_imports(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for name in BANNED_CRATES {
        let used = occurrences(text, name).any(|(start, end)| {
            text[end..].starts_with("::")
                || text[..start].trim_end().ends_with("use")
                || text[..start].trim_end().ends_with("crate")
        });
        if used {
            found.push(name.to_owned());
        }
    }
    for path in BANNED_STD_PATHS {
        if occurrences(text, path).next().is_some() {
            found.push(path.to_owned());
        }
    }
    found
}

/// Every file under `<crate_dir>/src/core/` that imports a banned path, as
/// `<file>: <path>, <path>` lines.
pub fn core_violations(crate_dir: &Path) -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    rust_files(&crate_dir.join("src/core"), &mut files)?;
    files.sort();
    let mut violations = Vec::new();
    for file in files {
        let banned = banned_imports(&fs::read_to_string(&file)?);
        if !banned.is_empty() {
            violations.push(format!("{}: {}", file.display(), banned.join(", ")));
        }
    }
    Ok(violations)
}

/// Every file under `<crate_dir>/src/core/` whose text holds `needle`.
#[allow(dead_code, reason = "only crates with an extra purity rule call it")]
pub fn core_files_holding(crate_dir: &Path, needle: &str) -> io::Result<Vec<String>> {
    let mut files = Vec::new();
    rust_files(&crate_dir.join("src/core"), &mut files)?;
    files.sort();
    let mut found = Vec::new();
    for file in files {
        if fs::read_to_string(&file)?.contains(needle) {
            found.push(file.display().to_string());
        }
    }
    Ok(found)
}

/// The purity test every component crate's `arch_test.rs` runs.
#[macro_export]
macro_rules! core_purity_test {
    () => {
        #[test]
        fn core_imports_no_framework_decoder_colour_or_process() -> std::io::Result<()> {
            let crate_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
            let violations = core_purity::core_violations(crate_dir)?;
            assert!(
                violations.is_empty(),
                "core files import banned paths:\n{}",
                violations.join("\n")
            );
            Ok(())
        }
    };
}
