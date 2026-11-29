use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use config_loader::adapters::secondary::yaml_value::yaml_serde::yaml_value::parse_yaml;
use config_loader::core::application::rule_file::RuleFile;
use config_loader::core::application::rule_files::RuleFiles;
use config_loader::core::domain::config_error::ConfigError;
use config_loader::core::domain::origin::Origin;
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

/// Rule files in memory, by path relative to the project folder: each rule
/// path lists the files at it or under it, sorted by path.
struct MemoryRuleFiles(BTreeMap<String, String>);

impl RuleFiles for MemoryRuleFiles {
    fn files(&self, _cwd: &Path, rule_paths: &[String]) -> Result<Vec<RuleFile>, ConfigError> {
        let mut files = Vec::new();
        for rule_path in rule_paths {
            let folder = format!("{}/", rule_path.trim_end_matches('/'));
            let found: Vec<(&String, &String)> = self
                .0
                .iter()
                .filter(|(path, _)| *path == rule_path || path.starts_with(&folder))
                .collect();
            if found.is_empty() {
                return Err(ConfigError::RulePathNotFound {
                    path: rule_path.clone(),
                    origin: Origin::Default,
                });
            }
            for (path, text) in found {
                let extension = std::path::Path::new(path).extension();
                if !extension.is_some_and(|e| {
                    e.eq_ignore_ascii_case("yaml") || e.eq_ignore_ascii_case("yml")
                }) {
                    continue;
                }
                let origin = Origin::RuleFile(path.clone());
                let tree = parse_yaml(text).map_err(|message| ConfigError::Parse {
                    origin: origin.clone(),
                    message,
                })?;
                files.push(RuleFile { origin, tree });
            }
        }
        Ok(files)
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
    /// A `smartsa.yaml` in the folder of the run besides `file`.
    pub folder_file: Option<String>,
    pub config_flag: Option<String>,
    pub env: BTreeMap<String, String>,
    pub flags: Vec<SettingsFlag>,
    pub sets: Vec<String>,
    /// Rule files of the scenario, by path relative to the project folder:
    /// written to the temp folder at the component level, kept in memory at
    /// the slice level.
    pub rule_files: BTreeMap<String, String>,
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
            folder_file: None,
            config_flag: None,
            env: BTreeMap::new(),
            flags: Vec::new(),
            sets: Vec::new(),
            rule_files: BTreeMap::new(),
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

    /// Adds `more` at the end of the settings file text.
    pub fn append_file(&mut self, more: &str) {
        let (_, text) = self.file.as_mut().expect("a settings file to edit");
        text.push_str(more);
    }

    /// Keeps the settings file text as `smartsa.yaml` in the folder of the
    /// run, so a later step can name another settings file.
    pub fn keep_folder_file(&mut self) {
        self.folder_file = Some(self.file_text().to_owned());
    }

    /// Adds a rule file at `path`, relative to the project folder.
    pub fn add_rule_file(&mut self, path: &str, text: &str) {
        self.rule_files.insert(path.to_owned(), text.to_owned());
    }

    /// The path of the scenario's rule file of rule `id`.
    pub fn rule_path_of(&self, id: &str) -> String {
        let names = [format!("/{id}.yaml"), format!("/{id}.yml")];
        self.rule_files
            .keys()
            .find(|path| names.iter().any(|name| path.ends_with(name.as_str())))
            .cloned()
            .unwrap_or_else(|| panic!("the scenario has no rule file of {id}"))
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
                if let Some(text) = &self.folder_file {
                    files.insert(cwd.join("smartsa.yaml"), text.clone());
                }
                if let Some((name, text)) = &self.file {
                    files.insert(cwd.join(name), text.clone());
                }
                ConfigLoaderConfig::gateway_with(
                    Box::new(MemorySource(files)),
                    Box::new(MemoryRuleFiles(self.rule_files.clone())),
                )
            }
            Level::Component => {
                if let Some(text) = &self.folder_file {
                    fs::write(cwd.join("smartsa.yaml"), text)
                        .expect("folder settings file written");
                }
                if let Some((name, text)) = &self.file {
                    let path = cwd.join(name);
                    if let Some(parent) = path.parent() {
                        fs::create_dir_all(parent).expect("folder of the settings file");
                    }
                    fs::write(path, text).expect("settings file written");
                }
                for (name, text) in &self.rule_files {
                    let path = cwd.join(name);
                    if let Some(parent) = path.parent() {
                        fs::create_dir_all(parent).expect("folder of the rule file");
                    }
                    fs::write(path, text).expect("rule file written");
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
