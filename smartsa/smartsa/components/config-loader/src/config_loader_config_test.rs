use std::path::Path;

use super::ConfigLoaderConfig;
use crate::adapters::secondary::yaml_file::yaml_serde::text_source::TextSource;
use crate::core::application::load_config::LoadConfig;
use crate::core::application::load_request::LoadRequest;

/// The start rules in the order of the start-rules spec.
const START_ORDER: [&str; 10] = [
    "N01", "D01", "L01", "L05", "C01", "C06", "U02", "S01", "S03", "T02",
];

/// One settings file text, whatever path is asked for.
struct OneFile(String);

impl TextSource for OneFile {
    fn read(&self, _path: &Path) -> Result<Option<String>, String> {
        Ok(Some(self.0.clone()))
    }
}

fn rule_ids_for(rules: &[&str]) -> Vec<String> {
    let text = format!(
        "settings:\n  model: fake-model:1b\n  rules: [{}]\n",
        rules.join(", ")
    );
    let loader = ConfigLoaderConfig::loader(Box::new(OneFile(text)));
    let loaded = loader
        .load(&LoadRequest::default())
        .unwrap_or_else(|error| panic!("load failed: {}", error.text()));
    loaded.config.rule_ids()
}

#[test]
fn the_built_in_rules_come_in_the_start_rule_order() {
    let mut reversed = START_ORDER;
    reversed.reverse();
    assert_eq!(rule_ids_for(&reversed), START_ORDER);
}

#[test]
fn only_the_named_built_in_rules_are_on() {
    assert_eq!(rule_ids_for(&["S01", "N01"]), ["N01", "S01"]);
}
