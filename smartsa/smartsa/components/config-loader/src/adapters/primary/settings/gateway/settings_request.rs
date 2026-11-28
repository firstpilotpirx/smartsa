use std::collections::BTreeMap;
use std::path::PathBuf;

use super::settings_flag::SettingsFlag;

/// What another component hands in to get the merged settings of one run.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SettingsRequest {
    pub cwd: PathBuf,
    pub config_flag: Option<String>,
    pub env: BTreeMap<String, String>,
    pub flags: Vec<SettingsFlag>,
    pub sets: Vec<String>,
    pub only_rules: Vec<String>,
    pub skip_rules: Vec<String>,
}
