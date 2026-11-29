pub mod check_failure;
pub mod color_choice;
pub mod config;
pub mod config_error;
pub mod example;
pub mod fail_on;
pub mod key_path;
pub mod language_set;
pub mod line_limit;
pub mod origin;
pub mod pair_kind;
pub mod rule;
pub mod rule_match;
pub mod rule_prompt;
pub mod scope;
pub mod secret;
pub mod settings;
pub mod severity;
mod text_enum;
pub mod value;
pub mod verdict;

#[cfg(test)]
#[allow(
    clippy::must_use_candidate,
    reason = "test-only sample builders; a must_use mark adds nothing to tests"
)]
pub mod test_fixtures;
