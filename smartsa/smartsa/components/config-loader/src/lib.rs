//! Config loader: the smartsa settings, four layers merged key by key, and the
//! settings file check.
//!
//! Other components use only the gateway types re-exported here. The modules
//! are public for this crate's own integration tests.

#[doc(hidden)]
pub mod adapters;
mod config_loader_config;
#[doc(hidden)]
pub mod core;

pub use adapters::primary::settings::gateway::merged_settings::MergedSettings;
pub use adapters::primary::settings::gateway::rule_view::{
    ExampleView, LanguageSetView, LineLimitView, RulePromptView, RuleView,
};
pub use adapters::primary::settings::gateway::settings_error::SettingsError;
pub use adapters::primary::settings::gateway::settings_flag::SettingsFlag;
pub use adapters::primary::settings::gateway::settings_gateway::SettingsGateway;
pub use adapters::primary::settings::gateway::settings_request::SettingsRequest;
pub use adapters::primary::settings::gateway::settings_views::{CacheView, LlmView, StatsView};
pub use adapters::secondary::yaml_file::yaml_serde::text_source::TextSource;
pub use config_loader_config::ConfigLoaderConfig;
pub use core::domain::color_choice::ColorChoice;
pub use core::domain::fail_on::FailOn;
