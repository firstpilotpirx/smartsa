use crate::core::application::run_command::RunCommand;
use crate::core::application::run_failure::RunFailure;
use crate::core::application::settings_source::SettingsSource;
use crate::core::application::settings_view::SettingsView;
use crate::core::domain::check_config::CheckConfig;
use crate::core::domain::language_filter::LanguageFilter;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::rule_filter::RuleFilter;

/// A fake settings source fed from a small fixture text, one `key: value`
/// per line:
///
/// ```text
/// base: develop
/// base_origin: smartsa.yaml
/// rules: N01, D01
/// rule: N01 | method | 1 | Query method with a side effect
/// rule: T90 | method | 1 | Test checks nothing | tested_code
/// rule: T91 | method | 1 | Test checks nothing | tested_code | {dir}/../impl/{stem}.{ext}
/// name_regex: N01 | ^Get
/// rule_lines: N03 | 1 | 200
/// exclude: **/Generated.java
/// stats_dir: build/stats
/// error: smartsa.yaml: rules.N01.severity: bad value fatal
/// hint: use one of: error, warning, hint
/// ```
///
/// A `rule` line is one turned-on rule: id, scope, votes, name and, for a
/// two-file rule, its pair kind and maybe the pair path patterns of its one
/// Go language set; a `name_regex` line gives a rule's Go language set
/// that name regex; a `rule_lines` line gives a rule its own size limit
/// (min and max lines); `exclude` lines are the exclude globs; `stats_dir` is the stats folder (else `.smartsa/stats`),
/// and `--no-stats` turns the stats off; its id joins
/// the known ids. With `error`, every load fails with it. Without, an
/// unknown id or prefix in the rule options fails as the real loader does;
/// else the view prints the mode line and the base.
#[derive(Debug, Clone, Default)]
pub struct FixtureSettingsSource {
    base: String,
    base_origin: String,
    rules: Vec<String>,
    filters: Vec<RuleFilter>,
    exclude_paths: Vec<String>,
    stats_dir: Option<String>,
    failure: Option<RunFailure>,
}

/// No fixture text at all: the project has no settings file.
const NO_FILE: (&str, &str) = (
    "no settings file ./smartsa.yaml",
    "create smartsa.yaml (see docs/smartsa.example.yaml) or name one with -c",
);

impl FixtureSettingsSource {
    /// The source the fixture text describes; `None` is a missing settings file.
    #[must_use]
    pub fn from_text(text: Option<&str>) -> Self {
        let Some(text) = text else {
            return Self {
                failure: Some(RunFailure {
                    text: NO_FILE.0.into(),
                    hint: NO_FILE.1.into(),
                }),
                ..Self::default()
            };
        };
        let mut source = Self {
            base: "main".into(),
            base_origin: "default".into(),
            ..Self::default()
        };
        let mut error = None;
        let mut hint = String::new();
        let mut name_regexes = Vec::new();
        let mut rule_lines = Vec::new();
        for line in text.lines() {
            let Some((key, value)) = line.split_once(": ") else {
                continue;
            };
            let value = value.trim().to_owned();
            match key.trim() {
                "base" => source.base = value,
                "base_origin" => source.base_origin = value,
                "rules" => {
                    source.rules.extend(value.split(", ").map(str::to_owned));
                }
                "rule" => {
                    if let Some(filter) = rule_filter(&value) {
                        source.rules.push(filter.id.clone());
                        source.filters.push(filter);
                    }
                }
                "name_regex" => name_regexes.push(value),
                "rule_lines" => rule_lines.push(value),
                "exclude" => source.exclude_paths.push(value),
                "stats_dir" => source.stats_dir = Some(value),
                "error" => error = Some(value),
                "hint" => hint = value,
                _ => {}
            }
        }
        for value in name_regexes {
            source.add_name_regex(&value);
        }
        for value in rule_lines {
            source.add_rule_lines(&value);
        }
        source.failure = error.map(|text| RunFailure { text, hint });
        source
    }

    /// `P01 | ^Get`: the rule's one Go language set gets the name regex.
    fn add_name_regex(&mut self, value: &str) {
        let Some((id, regex)) = value.split_once(" | ") else {
            return;
        };
        let Some(filter) = self
            .filters
            .iter_mut()
            .find(|filter| filter.id == id.trim())
        else {
            return;
        };
        if filter.language_sets.is_empty() {
            filter.language_sets.push(LanguageFilter {
                languages: vec!["go".to_owned()],
                ..LanguageFilter::default()
            });
        }
        for set in &mut filter.language_sets {
            set.name_regex = Some(regex.trim().to_owned());
        }
    }

    /// `N03 | 1 | 200`: the rule gets its own size limit.
    fn add_rule_lines(&mut self, value: &str) {
        let parts: Vec<&str> = value.split(" | ").map(str::trim).collect();
        let [id, min, max] = parts.as_slice() else {
            return;
        };
        let (Ok(min), Ok(max)) = (min.parse(), max.parse()) else {
            return;
        };
        if let Some(filter) = self.filters.iter_mut().find(|filter| filter.id == *id) {
            filter.lines = Some(LineLimit { min, max });
        }
    }

    /// The first `--rule` or `--skip-rule` entry that is neither a known id
    /// nor a prefix of one fails, naming its origin, as the real loader does.
    fn unknown_rule(&self, command: &RunCommand) -> Option<RunFailure> {
        let unknown = |entries: &[String], origin: &str| {
            entries
                .iter()
                .find(|entry| !self.rules.iter().any(|id| id.starts_with(entry.as_str())))
                .map(|entry| (entry.clone(), origin.to_owned()))
        };
        let named: Vec<String> = command
            .settings
            .iter()
            .filter(|setting| setting.key == "settings.rules")
            .flat_map(|setting| list_items(&setting.value))
            .collect();
        let (entry, origin) =
            unknown(&named, "--rule").or_else(|| unknown(&command.skip_rules, "--skip-rule"))?;
        let mut known = self.rules.clone();
        known.sort();
        known.dedup();
        Some(RunFailure {
            text: format!("unknown rule or prefix {entry} (from {origin})"),
            hint: format!("use one of: {}", known.join(", ")),
        })
    }
}

/// The items of a named setting's YAML list of quoted strings, `["N01", "D"]`.
fn list_items(value: &str) -> Vec<String> {
    value
        .trim_matches(|c| c == '[' || c == ']')
        .split(',')
        .map(|item| item.trim().trim_matches('"').to_owned())
        .filter(|item| !item.is_empty())
        .collect()
}

/// `N01 | method | 1 | Query method with a side effect`, or a two-file rule
/// with its pair kind: `T90 | method | 1 | Test checks nothing | tested_code`,
/// and maybe its Go pair path patterns, comma-separated, last.
fn rule_filter(value: &str) -> Option<RuleFilter> {
    let parts: Vec<&str> = value.split(" | ").map(str::trim).collect();
    let (id, scope, votes, name, pair, pair_paths) = match parts.as_slice() {
        [id, scope, votes, name] => (id, scope, votes, name, None, None),
        [id, scope, votes, name, pair] => (id, scope, votes, name, Some((*pair).to_owned()), None),
        [id, scope, votes, name, pair, paths] => (
            id,
            scope,
            votes,
            name,
            Some((*pair).to_owned()),
            Some(
                paths
                    .split(',')
                    .map(|path| path.trim().to_owned())
                    .collect(),
            ),
        ),
        _ => return None,
    };
    let language_sets = pair_paths.map_or_else(Vec::new, |pair_paths| {
        vec![LanguageFilter {
            languages: vec!["go".to_owned()],
            pair_paths: Some(pair_paths),
            ..LanguageFilter::default()
        }]
    });
    Some(RuleFilter {
        id: (*id).to_owned(),
        name: (*name).to_owned(),
        severity: "error".to_owned(),
        scope: (*scope).to_owned(),
        votes: votes.parse().ok()?,
        pair,
        language_sets,
        ..RuleFilter::default()
    })
}

impl SettingsSource for FixtureSettingsSource {
    fn load(&self, command: &RunCommand) -> Result<Box<dyn SettingsView>, RunFailure> {
        if let Some(failure) = self.failure.clone().or_else(|| self.unknown_rule(command)) {
            return Err(failure);
        }
        let flag = command
            .settings
            .iter()
            .rev()
            .find(|setting| setting.key == "settings.base");
        let (base, base_origin) = match flag {
            Some(setting) => (
                setting.value.trim_matches('"').to_owned(),
                format!("flag {}", setting.flag),
            ),
            None => (self.base.clone(), self.base_origin.clone()),
        };
        let stats = !command
            .settings
            .iter()
            .any(|setting| setting.key == "settings.stats" && setting.value == "false");
        Ok(Box::new(FixtureView {
            base,
            base_origin,
            filters: self.filters.clone(),
            exclude_paths: self.exclude_paths.clone(),
            stats,
            stats_dir: self
                .stats_dir
                .clone()
                .unwrap_or_else(|| ".smartsa/stats".to_owned()),
        }))
    }
}

struct FixtureView {
    base: String,
    base_origin: String,
    filters: Vec<RuleFilter>,
    exclude_paths: Vec<String>,
    stats: bool,
    stats_dir: String,
}

impl SettingsView for FixtureView {
    fn base(&self) -> (String, String) {
        (self.base.clone(), self.base_origin.clone())
    }

    fn print(&self, mode_line: &str, mode_origin: &str) -> String {
        format!(
            "mode: {mode_line}  # from {mode_origin}\nsettings.base: {}  # from {}\n",
            self.base, self.base_origin
        )
    }

    fn exclude_paths(&self) -> Vec<String> {
        self.exclude_paths.clone()
    }

    fn lines(&self) -> LineLimit {
        LineLimit { min: 1, max: 1000 }
    }

    fn rules(&self) -> Vec<RuleFilter> {
        self.filters.clone()
    }

    fn check_config(&self) -> CheckConfig {
        CheckConfig {
            model: "qwen2.5-coder-14b-instruct-mlx".to_owned(),
            temperature: "0".to_owned(),
            parallel: 1,
            fail_on: "error".to_owned(),
            color: "auto".to_owned(),
            stats: self.stats,
            stats_dir: self.stats_dir.clone().into(),
            ..CheckConfig::default()
        }
    }
}
