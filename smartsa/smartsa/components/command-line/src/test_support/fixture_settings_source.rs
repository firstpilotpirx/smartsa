use crate::core::application::run_command::RunCommand;
use crate::core::application::run_failure::RunFailure;
use crate::core::application::settings_source::SettingsSource;
use crate::core::application::settings_view::SettingsView;
use crate::core::domain::check_config::CheckConfig;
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
/// error: smartsa.yaml: rules.N01.severity: bad value fatal
/// hint: use one of: error, warning, hint
/// ```
///
/// A `rule` line is one enabled rule: id, scope, votes, name; its id joins
/// the known ids. With `error`, every load fails with it. Without, an
/// unknown id in the rule options fails as the real loader does; else the
/// view prints the mode line and the base.
#[derive(Debug, Clone, Default)]
pub struct FixtureSettingsSource {
    base: String,
    base_origin: String,
    rules: Vec<String>,
    filters: Vec<RuleFilter>,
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
                "error" => error = Some(value),
                "hint" => hint = value,
                _ => {}
            }
        }
        source.failure = error.map(|text| RunFailure { text, hint });
        source
    }

    fn unknown_rule(&self, command: &RunCommand) -> Option<RunFailure> {
        let unknown = command
            .rules
            .iter()
            .chain(&command.skip_rules)
            .find(|id| !self.rules.contains(id))?;
        Some(RunFailure {
            text: format!("unknown rule {unknown}"),
            hint: format!("use one of: {}", self.rules.join(", ")),
        })
    }
}

/// `N01 | method | 1 | Query method with a side effect`.
fn rule_filter(value: &str) -> Option<RuleFilter> {
    let parts: Vec<&str> = value.split(" | ").map(str::trim).collect();
    let [id, scope, votes, name] = parts.as_slice() else {
        return None;
    };
    Some(RuleFilter {
        id: (*id).to_owned(),
        name: (*name).to_owned(),
        enabled: true,
        severity: "error".to_owned(),
        scope: (*scope).to_owned(),
        votes: votes.parse().ok()?,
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
        Ok(Box::new(FixtureView {
            base,
            base_origin,
            filters: self.filters.clone(),
        }))
    }
}

struct FixtureView {
    base: String,
    base_origin: String,
    filters: Vec<RuleFilter>,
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
        Vec::new()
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
            ..CheckConfig::default()
        }
    }
}
