use std::path::PathBuf;

use super::MergedSettings;
use crate::adapters::primary::settings::gateway::settings_views::{CacheView, LlmView, StatsView};
use crate::core::application::loaded::Loaded;
use crate::core::domain::test_fixtures::config;

fn merged() -> MergedSettings {
    let mut config = config();
    config.settings.only_changed_lines = true;
    MergedSettings::new(Loaded {
        config,
        entries: Vec::new(),
        api_key: None,
        api_key_var: "SMARTSA_LLM_API_KEY".into(),
    })
}

#[test]
fn the_llm_view_holds_the_server_settings_and_the_key_variable() {
    assert_eq!(
        merged().llm(),
        LlmView {
            url: "http://localhost:11434/v1".into(),
            model: "fake-model:1b".into(),
            temperature: "0".into(),
            api_key_env: "SMARTSA_LLM_API_KEY".into(),
            timeout_seconds: 60,
            retries: 2,
            parallel: 1,
        }
    );
}

#[test]
fn the_cache_view_holds_the_switch_and_the_folder() {
    assert_eq!(
        merged().cache(),
        CacheView {
            enabled: true,
            dir: PathBuf::from(".smartsa/cache"),
        }
    );
}

#[test]
fn the_stats_view_holds_the_switch_and_the_folder() {
    assert_eq!(
        merged().stats(),
        StatsView {
            enabled: true,
            dir: PathBuf::from(".smartsa/stats"),
        }
    );
}

#[test]
fn the_template_the_changed_lines_switch_and_the_model_are_read() {
    let merged = merged();
    assert_eq!(merged.prompt_template(), "RULE: {name}\n");
    assert_eq!(merged.pair_prompt_template(), "PAIR: {name}\n");
    assert!(merged.only_changed_lines());
    assert_eq!(merged.model(), "fake-model:1b");
}
