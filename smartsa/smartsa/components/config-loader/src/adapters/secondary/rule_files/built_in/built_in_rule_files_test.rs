use std::path::Path;

use super::BuiltInRuleFiles;
use crate::core::application::rule_files::RuleFiles;
use crate::core::domain::origin::Origin;
use crate::core::domain::value::Value;

#[test]
fn the_start_rules_come_in_the_start_rule_order() {
    let files = BuiltInRuleFiles::new()
        .files(Path::new("/project"), &[])
        .unwrap();
    let origins: Vec<String> = files.iter().map(|f| f.origin.to_string()).collect();
    assert_eq!(
        origins,
        [
            "N01", "N03", "N04", "N06", "N12", "N14", "N13", "N09", "N19", "D01", "L05", "L06",
            "C01", "C06", "E03", "U02", "U03", "S01", "S03", "S10", "P08", "P03", "J12", "J13",
            "J16", "T17", "T01", "K14", "K01", "DD04", "DD01", "DD03", "X01", "X05", "X08"
        ]
        .map(|id| format!("built-in {id}.yaml"))
    );
}

#[test]
fn each_file_holds_the_id_of_its_name() {
    let files = BuiltInRuleFiles::new()
        .files(Path::new("/project"), &[])
        .unwrap();
    for file in files {
        let Origin::BuiltInRule(name) = &file.origin else {
            panic!("not a built-in origin: {:?}", file.origin);
        };
        let stem = name.trim_end_matches(".yaml");
        assert_eq!(file.tree.child("id"), Some(&Value::Str(stem.to_owned())));
        assert_eq!(file.tree.child("enabled"), None, "{name} keeps enabled");
    }
}
