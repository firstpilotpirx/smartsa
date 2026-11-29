use std::path::Path;

use crate::adapters::secondary::yaml_value::yaml_serde::yaml_value::parse_yaml;
use crate::core::application::rule_file::RuleFile;
use crate::core::application::rule_files::RuleFiles;
use crate::core::domain::config_error::ConfigError;
use crate::core::domain::origin::Origin;

/// The start rules built into the binary, in the start-rule order.
const BUILT_IN: [(&str, &str); 15] = [
    ("N01.yaml", include_str!("../../../../../rules/N01.yaml")),
    ("D01.yaml", include_str!("../../../../../rules/D01.yaml")),
    ("L01.yaml", include_str!("../../../../../rules/L01.yaml")),
    ("L05.yaml", include_str!("../../../../../rules/L05.yaml")),
    ("C01.yaml", include_str!("../../../../../rules/C01.yaml")),
    ("C06.yaml", include_str!("../../../../../rules/C06.yaml")),
    ("U02.yaml", include_str!("../../../../../rules/U02.yaml")),
    ("S01.yaml", include_str!("../../../../../rules/S01.yaml")),
    ("S03.yaml", include_str!("../../../../../rules/S03.yaml")),
    ("T02.yaml", include_str!("../../../../../rules/T02.yaml")),
    ("T17.yaml", include_str!("../../../../../rules/T17.yaml")),
    ("K06.yaml", include_str!("../../../../../rules/K06.yaml")),
    ("K09.yaml", include_str!("../../../../../rules/K09.yaml")),
    ("K14.yaml", include_str!("../../../../../rules/K14.yaml")),
    ("X01.yaml", include_str!("../../../../../rules/X01.yaml")),
];

/// The rule files embedded in the binary; the rule paths do not reach them.
#[derive(Debug, Default)]
pub struct BuiltInRuleFiles;

impl BuiltInRuleFiles {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl RuleFiles for BuiltInRuleFiles {
    fn files(&self, _cwd: &Path, _rule_paths: &[String]) -> Result<Vec<RuleFile>, ConfigError> {
        BUILT_IN
            .iter()
            .map(|(name, text)| {
                let origin = Origin::BuiltInRule((*name).to_owned());
                let tree = parse_yaml(text).map_err(|message| ConfigError::Parse {
                    origin: origin.clone(),
                    message,
                })?;
                Ok(RuleFile { origin, tree })
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "built_in_rule_files_test.rs"]
mod built_in_rule_files_test;
