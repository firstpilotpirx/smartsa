use crate::core::application::run_command::RunCommand;
use crate::core::application::run_failure::RunFailure;
use crate::core::application::settings_source::SettingsSource;
use crate::core::application::settings_view::SettingsView;

/// A fake settings source fed from a small fixture text, one `key: value`
/// per line:
///
/// ```text
/// base: develop
/// base_origin: smartsa.yaml
/// rules: N01, D01
/// error: smartsa.yaml: rules.N01.severity: bad value fatal
/// hint: use one of: error, warning, hint
/// ```
///
/// With `error`, every load fails with it. Without, an unknown id in the
/// rule options fails as the real loader does; else the view prints the
/// mode line and the base.
#[derive(Debug, Clone, Default)]
pub struct FixtureSettingsSource {
    base: String,
    base_origin: String,
    rules: Vec<String>,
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
                    source.rules = value.split(", ").map(str::to_owned).collect();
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
        let view = match flag {
            Some(setting) => FixtureView {
                base: setting.value.trim_matches('"').to_owned(),
                base_origin: format!("flag {}", setting.flag),
            },
            None => FixtureView {
                base: self.base.clone(),
                base_origin: self.base_origin.clone(),
            },
        };
        Ok(Box::new(view))
    }
}

struct FixtureView {
    base: String,
    base_origin: String,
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
}
