use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use config_loader::{
    ConfigLoaderConfig, MergedSettings, SettingsError, SettingsFlag, SettingsRequest, TextSource,
};
use tempfile::TempDir;

const VALID: &str = include_str!("../fixtures/valid.smartsa.yaml");
const EXAMPLE: &str = include_str!("../../../../../../docs/smartsa.example.yaml");

/// Which infra a target runs the scenarios on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// Layers over in-memory file text.
    Slice,
    /// Layers over a temp folder on the disk.
    Component,
}

/// Settings file text in memory, by full path.
struct MemorySource(BTreeMap<PathBuf, String>);

impl TextSource for MemorySource {
    fn read(&self, path: &Path) -> Result<Option<String>, String> {
        Ok(self.0.get(path).cloned())
    }
}

/// One scenario: the settings file, the environment and flags, the result.
#[derive(Debug, cucumber::World)]
#[world(init = Self::new)]
pub struct SettingsWorld {
    level: Level,
    dir: TempDir,
    /// The settings file text and its path relative to the project folder.
    pub file: Option<(String, String)>,
    pub config_flag: Option<String>,
    pub env: BTreeMap<String, String>,
    pub flags: Vec<SettingsFlag>,
    pub sets: Vec<String>,
    pub only_rules: Vec<String>,
    pub result: Option<Result<MergedSettings, SettingsError>>,
    /// What a Then step compares with, set by a Given or When step.
    pub expected: Vec<String>,
}

impl SettingsWorld {
    fn new() -> Self {
        Self {
            level: crate::LEVEL,
            dir: tempfile::tempdir().expect("temp folder for the scenario"),
            file: None,
            config_flag: None,
            env: BTreeMap::new(),
            flags: Vec::new(),
            sets: Vec::new(),
            only_rules: Vec::new(),
            result: None,
            expected: Vec::new(),
        }
    }

    /// The valid fixture as `smartsa.yaml`.
    pub fn valid_file(&mut self) {
        self.file = Some(("smartsa.yaml".into(), VALID.to_owned()));
    }

    /// The project's example file as `smartsa.yaml`.
    pub fn example_file(&mut self) {
        self.file = Some(("smartsa.yaml".into(), EXAMPLE.to_owned()));
    }

    /// Changes the settings file text; `from` must be in it.
    pub fn edit_file(&mut self, from: &str, to: &str) {
        let (_, text) = self.file.as_mut().expect("a settings file to edit");
        assert!(text.contains(from), "the fixture holds no {from:?}");
        *text = text.replacen(from, to, 1);
    }

    /// Replaces the first line of rule `id` that starts with `prefix` by
    /// `line` (no line: removes it).
    pub fn edit_rule_line(&mut self, id: &str, prefix: &str, line: Option<&str>) {
        let (_, text) = self.file.as_mut().expect("a settings file to edit");
        let rule_start = text
            .find(&format!("  - id: {id}\n"))
            .unwrap_or_else(|| panic!("the fixture holds no rule {id}"));
        let offset = text[rule_start..]
            .find(&format!("\n{prefix}"))
            .unwrap_or_else(|| panic!("rule {id} holds no line {prefix:?}"));
        let start = rule_start + offset + 1;
        let end = text[start..]
            .find('\n')
            .map_or(text.len(), |i| start + i + 1);
        let replacement = line.map(|l| format!("{l}\n")).unwrap_or_default();
        text.replace_range(start..end, &replacement);
    }

    /// The settings file text of the scenario.
    pub fn file_text(&self) -> &str {
        self.file.as_ref().map_or("", |(_, text)| text.as_str())
    }

    /// The path of the settings file, as the user would name it.
    pub fn file_name(&self) -> String {
        self.file
            .as_ref()
            .map_or_else(|| "smartsa.yaml".to_owned(), |(name, _)| name.clone())
    }

    /// Moves the settings file to another path of the project.
    pub fn move_file(&mut self, name: &str) {
        if let Some((path, _)) = self.file.as_mut() {
            name.clone_into(path);
        }
    }

    pub fn add_flag(&mut self, flag: &str, key: &str, value: &str) {
        self.flags.push(SettingsFlag {
            flag: flag.to_owned(),
            key: key.to_owned(),
            value: value.to_owned(),
        });
    }

    /// Loads the merged settings through the gateway.
    pub fn load(&mut self) {
        let cwd = match self.level {
            Level::Slice => PathBuf::from("/project"),
            Level::Component => self.dir.path().to_path_buf(),
        };
        let gateway = match self.level {
            Level::Slice => {
                let mut files = BTreeMap::new();
                if let Some((name, text)) = &self.file {
                    files.insert(cwd.join(name), text.clone());
                }
                ConfigLoaderConfig::gateway(Box::new(MemorySource(files)))
            }
            Level::Component => {
                if let Some((name, text)) = &self.file {
                    let path = cwd.join(name);
                    if let Some(parent) = path.parent() {
                        fs::create_dir_all(parent).expect("folder of the settings file");
                    }
                    fs::write(path, text).expect("settings file written");
                }
                ConfigLoaderConfig::real_gateway()
            }
        };
        let request = SettingsRequest {
            cwd,
            config_flag: self.config_flag.clone(),
            env: self.env.clone(),
            flags: self.flags.clone(),
            sets: self.sets.clone(),
            only_rules: self.only_rules.clone(),
            skip_rules: Vec::new(),
        };
        self.result = Some(gateway.load(&request));
    }

    /// The merged view; fails the step when the load failed.
    pub fn view(&self) -> String {
        match self.result.as_ref().expect("the settings were loaded") {
            Ok(merged) => merged.print("branch against main", "default"),
            Err(error) => panic!(
                "the load failed: error: {} / hint: {}",
                error.text(),
                error.hint()
            ),
        }
    }

    /// The error of a failed load; fails the step when the load passed.
    pub fn error(&self) -> &SettingsError {
        match self.result.as_ref().expect("the settings were loaded") {
            Ok(_) => panic!("the load passed, a failure was expected"),
            Err(error) => error,
        }
    }

    /// The value and origin text the view shows for `key`.
    pub fn shown(&self, key: &str) -> (String, String) {
        let view = self.view();
        let start = format!("{key}: ");
        let line = view
            .lines()
            .find(|l| l.starts_with(&start))
            .unwrap_or_else(|| panic!("no {key} in the view:\n{view}"));
        let rest = &line[start.len()..];
        let (value, origin) = rest
            .rsplit_once("# from ")
            .unwrap_or_else(|| panic!("no origin on the line {line:?}"));
        (value.trim_end().to_owned(), origin.to_owned())
    }
}
