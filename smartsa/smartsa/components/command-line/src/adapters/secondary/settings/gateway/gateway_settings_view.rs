use config_loader::{LanguageSetView, LineLimitView, MergedSettings, RuleView};

use crate::core::application::settings_view::SettingsView;
use crate::core::domain::language_filter::LanguageFilter;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::rule_filter::RuleFilter;

/// The merged settings of Config loader's gateway, as the command line sees them.
pub struct GatewaySettingsView {
    merged: MergedSettings,
}

impl GatewaySettingsView {
    #[must_use]
    pub fn new(merged: MergedSettings) -> Self {
        Self { merged }
    }
}

impl SettingsView for GatewaySettingsView {
    fn base(&self) -> (String, String) {
        self.merged.base()
    }

    fn print(&self, mode_line: &str, mode_origin: &str) -> String {
        self.merged.print(mode_line, mode_origin)
    }

    fn exclude_paths(&self) -> Vec<String> {
        self.merged.exclude_paths()
    }

    fn lines(&self) -> LineLimit {
        limit(self.merged.lines())
    }

    fn rules(&self) -> Vec<RuleFilter> {
        self.merged.rules().iter().map(rule_filter).collect()
    }
}

fn limit(view: LineLimitView) -> LineLimit {
    LineLimit {
        min: view.min,
        max: view.max,
    }
}

fn rule_filter(rule: &RuleView) -> RuleFilter {
    RuleFilter {
        id: rule.id.clone(),
        name: rule.name.clone(),
        enabled: rule.enabled,
        scope: rule.scope.clone(),
        lines: rule.lines.map(limit),
        votes: rule.votes,
        language_sets: rule.language_sets.iter().map(language_filter).collect(),
    }
}

fn language_filter(set: &LanguageSetView) -> LanguageFilter {
    LanguageFilter {
        languages: set.languages.clone(),
        paths: set.paths.clone(),
        name_regex: set.name_regex.clone(),
        body_regex: set.body_regex.clone(),
        skip_if_regex: set.skip_if_regex.clone(),
    }
}
