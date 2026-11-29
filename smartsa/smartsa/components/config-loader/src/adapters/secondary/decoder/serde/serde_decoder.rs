use std::path::PathBuf;

use serde_path_to_error::Segment;

use super::config_dto::{
    ConfigDto, ExampleDto, LanguageSetDto, LineLimitDto, RuleDto, RulePromptDto, SettingsDto,
};
use crate::core::application::config_decoder::ConfigDecoder;
use crate::core::application::decode_error::DecodeError;
use crate::core::domain::color_choice::ColorChoice;
use crate::core::domain::config::Config;
use crate::core::domain::example::Example;
use crate::core::domain::fail_on::FailOn;
use crate::core::domain::key_path::KeyPath;
use crate::core::domain::language_set::LanguageSet;
use crate::core::domain::line_limit::LineLimit;
use crate::core::domain::pair_kind::PairKind;
use crate::core::domain::rule::Rule;
use crate::core::domain::rule_prompt::RulePrompt;
use crate::core::domain::scope::Scope;
use crate::core::domain::settings::Settings;
use crate::core::domain::severity::Severity;
use crate::core::domain::value::Value;
use crate::core::domain::verdict::Verdict;

/// Decodes the merged tree through serde DTOs with `deny_unknown_fields`;
/// `serde_path_to_error` gives the key path of a failure.
#[derive(Debug, Default)]
pub struct SerdeDecoder;

impl SerdeDecoder {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl ConfigDecoder for SerdeDecoder {
    fn decode(&self, tree: &Value) -> Result<Config, DecodeError> {
        let dto: ConfigDto = serde_path_to_error::deserialize(to_yaml(tree)).map_err(|error| {
            decode_error(
                tree,
                &KeyPath::root(),
                error.path(),
                &error.inner().to_string(),
            )
        })?;
        to_config(dto)
    }

    fn decode_rule(&self, key: &KeyPath, tree: &Value) -> Result<Rule, DecodeError> {
        let dto: RuleDto = serde_path_to_error::deserialize(to_yaml(tree))
            .map_err(|error| decode_error(tree, key, error.path(), &error.inner().to_string()))?;
        to_rule(dto, key)
    }
}

fn to_yaml(value: &Value) -> yaml_serde::Value {
    match value {
        Value::Null => yaml_serde::Value::Null,
        Value::Bool(flag) => yaml_serde::Value::Bool(*flag),
        Value::Number(text) => yaml_serde::from_str::<yaml_serde::Value>(text)
            .unwrap_or_else(|_| yaml_serde::Value::String(text.clone())),
        Value::Str(text) => yaml_serde::Value::String(text.clone()),
        Value::List(items) => yaml_serde::Value::Sequence(items.iter().map(to_yaml).collect()),
        Value::Map(pairs) => yaml_serde::Value::Mapping(
            pairs
                .iter()
                .map(|(key, value)| (yaml_serde::Value::String(key.clone()), to_yaml(value)))
                .collect(),
        ),
    }
}

/// Maps a serde failure to the key path at fault, placed under `prefix`.
fn decode_error(
    tree: &Value,
    prefix: &KeyPath,
    path: &serde_path_to_error::Path,
    message: &str,
) -> DecodeError {
    let key = key_path(prefix, path);
    if let Some(field) = quoted_after(message, "unknown field `") {
        return DecodeError::Unknown {
            key: with_field(key, &field),
        };
    }
    if let Some(field) = quoted_after(message, "missing field `") {
        return DecodeError::Missing {
            key: with_field(key, &field),
        };
    }
    DecodeError::BadValue {
        value: value_at(tree, path).map_or_else(String::new, text_of),
        key,
        allowed: Vec::new(),
    }
}

fn quoted_after(message: &str, prefix: &str) -> Option<String> {
    let rest = message.split_once(prefix)?.1;
    rest.split_once('`').map(|(field, _)| field.to_owned())
}

/// The path ends with `field` unless serde stopped one level up.
fn with_field(key: KeyPath, field: &str) -> KeyPath {
    if key.segments().last().is_some_and(|last| last == field) {
        key
    } else {
        key.key(field)
    }
}

fn key_path(prefix: &KeyPath, path: &serde_path_to_error::Path) -> KeyPath {
    let mut key = prefix.clone();
    for segment in path {
        match segment {
            Segment::Map { key: name } => key = key.key(name),
            Segment::Seq { index } => key = key.index(*index),
            Segment::Enum { .. } | Segment::Unknown => {}
        }
    }
    key
}

fn value_at<'a>(tree: &'a Value, path: &serde_path_to_error::Path) -> Option<&'a Value> {
    let mut node = tree;
    for segment in path {
        node = match (segment, node) {
            (Segment::Map { key }, _) => node.child(key)?,
            (Segment::Seq { index }, Value::List(items)) => items.get(*index)?,
            _ => return None,
        };
    }
    Some(node)
}

fn text_of(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(flag) => flag.to_string(),
        Value::Number(text) | Value::Str(text) => text.clone(),
        Value::List(_) => "a list".to_owned(),
        Value::Map(_) => "a map".to_owned(),
    }
}

fn pick<T>(
    text: &str,
    key: &KeyPath,
    parse: fn(&str) -> Option<T>,
    allowed: fn() -> Vec<String>,
) -> Result<T, DecodeError> {
    parse(text).ok_or_else(|| DecodeError::BadValue {
        key: key.clone(),
        value: text.to_owned(),
        allowed: allowed(),
    })
}

fn to_config(dto: ConfigDto) -> Result<Config, DecodeError> {
    Ok(Config {
        settings: to_settings(dto.settings)?,
        prompt_template: dto.prompt_template,
        change_prompt_template: dto.change_prompt_template,
        pair_prompt_template: dto.pair_prompt_template,
        rules: Vec::new(),
    })
}

fn to_settings(dto: SettingsDto) -> Result<Settings, DecodeError> {
    let key = KeyPath::root().key("settings");
    Ok(Settings {
        model: dto.model,
        temperature: dto.temperature.to_string(),
        exclude_paths: dto.exclude_paths,
        rule_paths: dto.rule_paths,
        rules: dto.rules,
        lines: to_lines(dto.lines),
        only_changed_lines: dto.only_changed_lines,
        llm_url: dto.llm_url,
        llm_api_key_env: dto.llm_api_key_env,
        llm_timeout_seconds: dto.llm_timeout_seconds,
        llm_retries: dto.llm_retries,
        parallel: dto.parallel,
        base: dto.base,
        fail_on: pick(
            &dto.fail_on,
            &key.key("fail_on"),
            FailOn::parse,
            FailOn::allowed,
        )?,
        color: pick(
            &dto.color,
            &key.key("color"),
            ColorChoice::parse,
            ColorChoice::allowed,
        )?,
        cache: dto.cache,
        cache_dir: PathBuf::from(dto.cache_dir),
        stats: dto.stats,
        stats_dir: PathBuf::from(dto.stats_dir),
    })
}

fn to_lines(dto: LineLimitDto) -> LineLimit {
    LineLimit {
        min: dto.min,
        max: dto.max,
    }
}

fn to_rule(dto: RuleDto, key: &KeyPath) -> Result<Rule, DecodeError> {
    let sets_key = key.key("language_sets");
    Ok(Rule {
        severity: pick(
            &dto.severity,
            &key.key("severity"),
            Severity::parse,
            Severity::allowed,
        )?,
        scope: pick(&dto.scope, &key.key("scope"), Scope::parse, Scope::allowed)?,
        id: dto.id,
        name: dto.name,
        lines: dto.lines.map(to_lines),
        votes: dto.votes,
        quote_required: dto.quote_required,
        callee_signatures: dto.callee_signatures,
        needs_message: dto.needs_message,
        report_unchanged_lines: dto.report_unchanged_lines,
        pair: dto
            .pair
            .map(|text| pick(&text, &key.key("pair"), PairKind::parse, PairKind::allowed))
            .transpose()?,
        prompt: to_prompt(dto.prompt),
        language_sets: dto
            .language_sets
            .into_iter()
            .enumerate()
            .map(|(position, set)| to_language_set(set, &sets_key.index(position)))
            .collect::<Result<_, _>>()?,
    })
}

fn to_prompt(dto: RulePromptDto) -> RulePrompt {
    RulePrompt {
        question: dto.question,
        violation_if: dto.violation_if,
        not_violation: dto.not_violation,
    }
}

fn to_language_set(dto: LanguageSetDto, key: &KeyPath) -> Result<LanguageSet, DecodeError> {
    let examples_key = key.key("examples");
    Ok(LanguageSet {
        languages: dto.languages,
        paths: dto.paths,
        name_regex: dto.name_regex,
        body_regex: dto.body_regex,
        skip_if_regex: dto.skip_if_regex,
        pair_paths: dto.pair_paths,
        examples: dto
            .examples
            .into_iter()
            .enumerate()
            .map(|(position, example)| to_example(example, &examples_key.index(position)))
            .collect::<Result<_, _>>()?,
    })
}

fn to_example(dto: ExampleDto, key: &KeyPath) -> Result<Example, DecodeError> {
    Ok(Example {
        verdict: pick(
            &dto.verdict,
            &key.key("verdict"),
            Verdict::parse,
            Verdict::allowed,
        )?,
        code: dto.code,
        quote: dto.quote,
        reason: dto.reason,
    })
}
