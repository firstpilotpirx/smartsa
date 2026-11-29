use std::path::Path;

use crate::adapters::secondary::yaml_value::yaml_serde::yaml_value::parse_yaml;
use crate::core::application::rule_file::RuleFile;
use crate::core::application::rule_files::RuleFiles;
use crate::core::domain::config_error::ConfigError;
use crate::core::domain::origin::Origin;

/// The start rules built into the binary, in the start-rule order.
const BUILT_IN: [(&str, &str); 35] = [
    ("N01.yaml", include_str!("../../../../../rules/N01.yaml")),
    ("N03.yaml", include_str!("../../../../../rules/N03.yaml")),
    ("N04.yaml", include_str!("../../../../../rules/N04.yaml")),
    ("N06.yaml", include_str!("../../../../../rules/N06.yaml")),
    ("N12.yaml", include_str!("../../../../../rules/N12.yaml")),
    ("N14.yaml", include_str!("../../../../../rules/N14.yaml")),
    ("N13.yaml", include_str!("../../../../../rules/N13.yaml")),
    ("N09.yaml", include_str!("../../../../../rules/N09.yaml")),
    ("N19.yaml", include_str!("../../../../../rules/N19.yaml")),
    ("D01.yaml", include_str!("../../../../../rules/D01.yaml")),
    ("L05.yaml", include_str!("../../../../../rules/L05.yaml")),
    ("L06.yaml", include_str!("../../../../../rules/L06.yaml")),
    ("C01.yaml", include_str!("../../../../../rules/C01.yaml")),
    ("C06.yaml", include_str!("../../../../../rules/C06.yaml")),
    ("E03.yaml", include_str!("../../../../../rules/E03.yaml")),
    ("U02.yaml", include_str!("../../../../../rules/U02.yaml")),
    ("U03.yaml", include_str!("../../../../../rules/U03.yaml")),
    ("S01.yaml", include_str!("../../../../../rules/S01.yaml")),
    ("S03.yaml", include_str!("../../../../../rules/S03.yaml")),
    ("S10.yaml", include_str!("../../../../../rules/S10.yaml")),
    ("P08.yaml", include_str!("../../../../../rules/P08.yaml")),
    ("P03.yaml", include_str!("../../../../../rules/P03.yaml")),
    ("J12.yaml", include_str!("../../../../../rules/J12.yaml")),
    ("J13.yaml", include_str!("../../../../../rules/J13.yaml")),
    ("J16.yaml", include_str!("../../../../../rules/J16.yaml")),
    ("T17.yaml", include_str!("../../../../../rules/T17.yaml")),
    ("T01.yaml", include_str!("../../../../../rules/T01.yaml")),
    ("K14.yaml", include_str!("../../../../../rules/K14.yaml")),
    ("K01.yaml", include_str!("../../../../../rules/K01.yaml")),
    ("DD04.yaml", include_str!("../../../../../rules/DD04.yaml")),
    ("DD01.yaml", include_str!("../../../../../rules/DD01.yaml")),
    ("DD03.yaml", include_str!("../../../../../rules/DD03.yaml")),
    ("X01.yaml", include_str!("../../../../../rules/X01.yaml")),
    ("X05.yaml", include_str!("../../../../../rules/X05.yaml")),
    ("X08.yaml", include_str!("../../../../../rules/X08.yaml")),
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
