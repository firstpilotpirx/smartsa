//! The settings tree and a rule file as serde reads them: every key required
//! (an unused one is `null`), no other key. Enum values stay text here; the decoder maps them
//! and names the allowed ones.

use serde::{Deserialize, Deserializer};

/// A key that must be present but may be `null`: serde would otherwise take
/// a missing `Option` field as `None`.
fn nullable<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfigDto {
    pub settings: SettingsDto,
    pub prompt_template: String,
    pub change_prompt_template: String,
    pub pair_prompt_template: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsDto {
    pub model: String,
    pub temperature: yaml_serde::Number,
    pub exclude_paths: Vec<String>,
    pub rule_paths: Vec<String>,
    pub rules: Vec<String>,
    pub lines: LineLimitDto,
    pub only_changed_lines: bool,
    pub llm_url: String,
    pub llm_api_key_env: String,
    pub llm_timeout_seconds: u32,
    pub llm_retries: u32,
    pub parallel: u32,
    pub base: String,
    pub fail_on: String,
    pub color: String,
    pub cache: bool,
    pub cache_dir: String,
    pub stats: bool,
    pub stats_dir: String,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub struct LineLimitDto {
    pub min: u32,
    pub max: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each bool is one independent rule file field"
)]
pub struct RuleDto {
    pub id: String,
    pub name: String,
    pub severity: String,
    pub scope: String,
    #[serde(deserialize_with = "nullable")]
    pub lines: Option<LineLimitDto>,
    pub votes: u32,
    pub quote_required: bool,
    pub callee_signatures: bool,
    pub needs_message: bool,
    pub report_unchanged_lines: bool,
    #[serde(deserialize_with = "nullable")]
    pub pair: Option<String>,
    pub prompt: RulePromptDto,
    pub language_sets: Vec<LanguageSetDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RulePromptDto {
    pub question: String,
    pub violation_if: Vec<String>,
    pub not_violation: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LanguageSetDto {
    pub languages: Vec<String>,
    #[serde(deserialize_with = "nullable")]
    pub paths: Option<Vec<String>>,
    #[serde(deserialize_with = "nullable")]
    pub name_regex: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub body_regex: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub skip_if_regex: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub pair_paths: Option<Vec<String>>,
    pub examples: Vec<ExampleDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExampleDto {
    pub verdict: String,
    pub code: String,
    #[serde(deserialize_with = "nullable")]
    pub quote: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub reason: Option<String>,
}
