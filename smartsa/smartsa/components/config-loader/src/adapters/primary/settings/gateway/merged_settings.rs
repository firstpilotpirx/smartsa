use super::rule_view::{LineLimitView, RuleView};
use super::settings_views::{CacheView, LlmView, StatsView};
use crate::core::application::loaded::Loaded;
use crate::core::domain::color_choice::ColorChoice;
use crate::core::domain::fail_on::FailOn;
use crate::core::domain::key_path::KeyPath;

const BASE_KEY: [&str; 2] = ["settings", "base"];

/// The merged settings, as another component reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergedSettings {
    loaded: Loaded,
}

impl MergedSettings {
    #[must_use]
    pub fn new(loaded: Loaded) -> Self {
        Self { loaded }
    }

    /// The `--print-config` view, `mode_line` and its origin first.
    #[must_use]
    pub fn print(&self, mode_line: &str, mode_origin: &str) -> String {
        self.loaded.print(mode_line, mode_origin)
    }

    /// `settings.base` and the origin text of its layer.
    #[must_use]
    pub fn base(&self) -> (String, String) {
        let key = BASE_KEY
            .iter()
            .fold(KeyPath::root(), |path, segment| path.key(segment));
        let origin = self
            .loaded
            .origin_of(&key)
            .map(ToString::to_string)
            .unwrap_or_default();
        (self.loaded.config.settings.base.clone(), origin)
    }

    #[must_use]
    pub fn fail_on(&self) -> FailOn {
        self.loaded.config.settings.fail_on
    }

    #[must_use]
    pub fn color(&self) -> ColorChoice {
        self.loaded.config.settings.color
    }

    /// The rule ids in file order.
    #[must_use]
    pub fn rule_ids(&self) -> Vec<String> {
        self.loaded.config.rule_ids()
    }

    /// `settings.exclude_paths`: the globs of files no mode checks.
    #[must_use]
    pub fn exclude_paths(&self) -> Vec<String> {
        self.loaded.config.settings.exclude_paths.clone()
    }

    /// `settings.lines`: the shared size limit of a piece.
    #[must_use]
    pub fn lines(&self) -> LineLimitView {
        self.loaded.config.settings.lines.into()
    }

    /// Every rule in file order.
    #[must_use]
    pub fn rules(&self) -> Vec<RuleView> {
        self.loaded
            .config
            .rules
            .iter()
            .map(RuleView::from)
            .collect()
    }

    /// The model server settings.
    #[must_use]
    pub fn llm(&self) -> LlmView {
        let settings = &self.loaded.config.settings;
        LlmView {
            url: settings.llm_url.clone(),
            model: settings.model.clone(),
            temperature: settings.temperature.clone(),
            api_key_env: settings.llm_api_key_env.clone(),
            timeout_seconds: settings.llm_timeout_seconds,
            retries: settings.llm_retries,
            parallel: settings.parallel,
        }
    }

    /// The result cache settings.
    #[must_use]
    pub fn cache(&self) -> CacheView {
        let settings = &self.loaded.config.settings;
        CacheView {
            enabled: settings.cache,
            dir: settings.cache_dir.clone(),
        }
    }

    /// The run stats settings.
    #[must_use]
    pub fn stats(&self) -> StatsView {
        let settings = &self.loaded.config.settings;
        StatsView {
            enabled: settings.stats,
            dir: settings.stats_dir.clone(),
        }
    }

    /// The shared prompt template.
    #[must_use]
    pub fn prompt_template(&self) -> String {
        self.loaded.config.prompt_template.clone()
    }

    /// The prompt template of a change piece.
    #[must_use]
    pub fn change_prompt_template(&self) -> String {
        self.loaded.config.change_prompt_template.clone()
    }

    /// The prompt template of a two-file rule's pair.
    #[must_use]
    pub fn pair_prompt_template(&self) -> String {
        self.loaded.config.pair_prompt_template.clone()
    }

    /// `settings.only_changed_lines`.
    #[must_use]
    pub fn only_changed_lines(&self) -> bool {
        self.loaded.config.settings.only_changed_lines
    }

    /// `settings.model`.
    #[must_use]
    pub fn model(&self) -> String {
        self.loaded.config.settings.model.clone()
    }
}

#[cfg(test)]
#[path = "merged_settings_test.rs"]
mod merged_settings_test;
