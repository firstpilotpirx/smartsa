use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::core::domain::diff_failure::DiffFailure;

/// The flags of every diff: plain text, no external tool, no context lines,
/// renames found, the usual `a/` and `b/` prefixes.
pub const DIFF_FLAGS: [&str; 6] = [
    "--no-color",
    "--no-ext-diff",
    "-U0",
    "--find-renames",
    "--src-prefix=a/",
    "--dst-prefix=b/",
];

/// What a finished `git` call gave.
pub struct GitOutput {
    pub success: bool,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

/// Runs `git -C <dir> <args>` with quoted paths turned off.
///
/// # Errors
///
/// `git` is not on the PATH or cannot be started.
pub fn run(dir: &Path, args: &[&str]) -> Result<GitOutput, DiffFailure> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "core.quotepath=false"])
        .args(args)
        .output()
        .map_err(|error| {
            if error.kind() == ErrorKind::NotFound {
                DiffFailure::git_missing()
            } else {
                DiffFailure::git_failed(args.first().copied().unwrap_or(""), &error.to_string())
            }
        })?;
    Ok(GitOutput {
        success: output.status.success(),
        stdout: output.stdout,
        stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
    })
}

/// Runs `git` and returns its standard output as text.
///
/// # Errors
///
/// `git` cannot run or exits with a failure.
pub fn text(dir: &Path, args: &[&str]) -> Result<String, DiffFailure> {
    let output = run(dir, args)?;
    if !output.success {
        return Err(DiffFailure::git_failed(&args.join(" "), &output.stderr));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The top folder of the repository that holds `cwd`.
///
/// # Errors
///
/// `cwd` is not inside a git repository, or `git` cannot run.
pub fn top_level(cwd: &Path) -> Result<PathBuf, DiffFailure> {
    let output = run(cwd, &["rev-parse", "--show-toplevel"])?;
    if !output.success {
        return Err(DiffFailure::not_a_repository(cwd));
    }
    Ok(PathBuf::from(
        String::from_utf8_lossy(&output.stdout).trim_end_matches(['\n', '\r']),
    ))
}

/// The commit id that `name` points to.
///
/// # Errors
///
/// `name` names no commit, or `git` cannot run.
pub fn commit_of(root: &Path, name: &str) -> Result<String, DiffFailure> {
    let spec = format!("{name}^{{commit}}");
    let output = run(root, &["rev-parse", "--verify", "--quiet", &spec])?;
    if !output.success {
        return Err(DiffFailure::unknown_ref(name));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
