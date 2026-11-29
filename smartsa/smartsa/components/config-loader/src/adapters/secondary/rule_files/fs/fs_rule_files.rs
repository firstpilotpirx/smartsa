use std::fs;
use std::path::Path;

use crate::adapters::secondary::yaml_value::yaml_serde::yaml_value::parse_yaml;
use crate::core::application::rule_file::RuleFile;
use crate::core::application::rule_files::RuleFiles;
use crate::core::domain::config_error::ConfigError;
use crate::core::domain::origin::Origin;

const EXTENSIONS: [&str; 2] = [".yaml", ".yml"];

/// The rule files under the rule paths on the disk: a folder is read with
/// its subfolders, a file is read as it is.
#[derive(Debug, Default)]
pub struct FsRuleFiles;

impl FsRuleFiles {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl RuleFiles for FsRuleFiles {
    /// A missing rule path fails with the default origin; the loader names
    /// the layer that set it.
    fn files(&self, cwd: &Path, rule_paths: &[String]) -> Result<Vec<RuleFile>, ConfigError> {
        let mut files = Vec::new();
        for rule_path in rule_paths {
            for shown in paths_under(cwd, rule_path)? {
                files.push(read_file(cwd, &shown)?);
            }
        }
        Ok(files)
    }
}

/// The rule file paths at or under `rule_path`, as the user would write
/// them, sorted.
fn paths_under(cwd: &Path, rule_path: &str) -> Result<Vec<String>, ConfigError> {
    let full = cwd.join(rule_path);
    if full.is_file() {
        return Ok(vec![rule_path.to_owned()]);
    }
    if !full.is_dir() {
        return Err(ConfigError::RulePathNotFound {
            path: rule_path.to_owned(),
            origin: Origin::Default,
        });
    }
    let mut inside = Vec::new();
    walk(&full, "", &mut inside).map_err(|message| ConfigError::Parse {
        origin: Origin::RuleFile(rule_path.to_owned()),
        message,
    })?;
    inside.sort();
    let base = rule_path.trim_end_matches('/');
    Ok(inside
        .into_iter()
        .map(|relative| format!("{base}/{relative}"))
        .collect())
}

/// Collects the paths, relative to the walk's root, of every rule file
/// under `folder`.
fn walk(folder: &Path, prefix: &str, found: &mut Vec<String>) -> Result<(), String> {
    let entries = fs::read_dir(folder).map_err(|error| error.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let relative = format!("{prefix}{name}");
        let path = entry.path();
        if path.is_dir() {
            walk(&path, &format!("{relative}/"), found)?;
        } else if EXTENSIONS.iter().any(|ext| name.ends_with(ext)) {
            found.push(relative);
        }
    }
    Ok(())
}

fn read_file(cwd: &Path, shown: &str) -> Result<RuleFile, ConfigError> {
    let origin = Origin::RuleFile(shown.to_owned());
    let parse_error = |message: String| ConfigError::Parse {
        origin: origin.clone(),
        message,
    };
    let text =
        fs::read_to_string(cwd.join(shown)).map_err(|error| parse_error(error.to_string()))?;
    let tree = parse_yaml(&text).map_err(parse_error)?;
    Ok(RuleFile { origin, tree })
}

#[cfg(test)]
#[path = "fs_rule_files_test.rs"]
mod fs_rule_files_test;
