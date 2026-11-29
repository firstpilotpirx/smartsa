use config_loader::{ExampleView, LanguageSetView, LineLimitView, MergedSettings, RuleView};

use crate::core::application::settings_view::SettingsView;
use crate::core::domain::check_config::CheckConfig;
use crate::core::domain::language_filter::LanguageFilter;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::rule_example::RuleExample;
use crate::core::domain::rule_filter::RuleFilter;
use crate::core::domain::rule_prompt::RulePrompt;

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

    fn check_config(&self) -> CheckConfig {
        let llm = self.merged.llm();
        let cache = self.merged.cache();
        let stats = self.merged.stats();
        CheckConfig {
            stats: stats.enabled,
            stats_dir: stats.dir,
            llm_url: llm.url,
            model: llm.model,
            temperature: llm.temperature,
            api_key_env: llm.api_key_env,
            timeout_seconds: llm.timeout_seconds,
            retries: llm.retries,
            parallel: llm.parallel,
            cache: cache.enabled,
            cache_dir: cache.dir,
            prompt_template: self.merged.prompt_template(),
            change_prompt_template: self.merged.change_prompt_template(),
            pair_prompt_template: self.merged.pair_prompt_template(),
            only_changed_lines: self.merged.only_changed_lines(),
            fail_on: self.merged.fail_on().as_str().to_owned(),
            color: self.merged.color().as_str().to_owned(),
        }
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
        severity: rule.severity.clone(),
        scope: rule.scope.clone(),
        lines: rule.lines.map(limit),
        votes: rule.votes,
        quote_required: rule.quote_required,
        needs_message: rule.needs_message,
        report_unchanged_lines: rule.report_unchanged_lines,
        pair: rule.pair.clone(),
        prompt: RulePrompt {
            question: rule.prompt.question.clone(),
            violation_if: rule.prompt.violation_if.clone(),
            not_violation: rule.prompt.not_violation.clone(),
        },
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
        pair_paths: set.pair_paths.clone(),
        examples: set.examples.iter().map(example).collect(),
    }
}

fn example(view: &ExampleView) -> RuleExample {
    RuleExample {
        verdict: view.verdict.clone(),
        code: view.code.clone(),
        quote: view.quote.clone(),
        reason: view.reason.clone(),
    }
}
