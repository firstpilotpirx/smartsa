//! Sample domain values for unit tests; invented values only.

use std::path::PathBuf;

use super::color_choice::ColorChoice;
use super::config::Config;
use super::fail_on::FailOn;
use super::language_set::LanguageSet;
use super::line_limit::LineLimit;
use super::rule::Rule;
use super::rule_prompt::RulePrompt;
use super::scope::Scope;
use super::settings::Settings;
use super::severity::Severity;

pub fn language_set(languages: &[&str]) -> LanguageSet {
    LanguageSet {
        languages: languages.iter().map(|l| (*l).to_owned()).collect(),
        paths: None,
        name_regex: None,
        body_regex: None,
        skip_if_regex: None,
        pair_paths: None,
        examples: Vec::new(),
    }
}

pub fn rule(id: &str) -> Rule {
    Rule {
        id: id.to_owned(),
        name: format!("Rule {id}"),
        severity: Severity::Error,
        scope: Scope::Method,
        lines: None,
        votes: 1,
        quote_required: true,
        callee_signatures: false,
        needs_message: false,
        report_unchanged_lines: false,
        pair: None,
        prompt: RulePrompt {
            question: "Does the code do the thing?".into(),
            violation_if: vec!["it does".into()],
            not_violation: vec!["it does not".into()],
        },
        language_sets: vec![language_set(&["java"])],
    }
}

pub fn settings() -> Settings {
    Settings {
        model: "fake-model:1b".into(),
        temperature: "0".into(),
        exclude_paths: Vec::new(),
        rule_paths: Vec::new(),
        rules: vec!["N01".into(), "D01".into()],
        lines: LineLimit { min: 3, max: 120 },
        only_changed_lines: false,
        llm_url: "http://localhost:11434/v1".into(),
        llm_api_key_env: "SMARTSA_LLM_API_KEY".into(),
        llm_timeout_seconds: 60,
        llm_retries: 2,
        parallel: 1,
        base: "main".into(),
        fail_on: FailOn::Error,
        color: ColorChoice::Auto,
        cache: true,
        cache_dir: PathBuf::from(".smartsa/cache"),
        stats: true,
        stats_dir: PathBuf::from(".smartsa/stats"),
    }
}

pub fn config() -> Config {
    Config {
        settings: settings(),
        prompt_template: "RULE: {name}\n".into(),
        change_prompt_template: "RULE: {name}\nBEFORE: {before}\n".into(),
        pair_prompt_template: "PAIR: {name}\n".into(),
        rules: vec![rule("N01"), rule("D01")],
    }
}
