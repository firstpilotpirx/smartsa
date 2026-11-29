use std::fs;
use std::path::Path;

use super::FsRuleFiles;
use crate::core::application::rule_files::RuleFiles;
use crate::core::domain::config_error::ConfigError;
use crate::core::domain::origin::Origin;
use crate::core::domain::value::Value;

fn write(root: &Path, path: &str, text: &str) {
    let full = root.join(path);
    fs::create_dir_all(full.parent().unwrap()).unwrap();
    fs::write(full, text).unwrap();
}

fn origins(root: &Path, rule_paths: &[&str]) -> Vec<String> {
    let paths: Vec<String> = rule_paths.iter().map(|p| (*p).to_owned()).collect();
    FsRuleFiles::new()
        .files(root, &paths)
        .unwrap()
        .iter()
        .map(|file| file.origin.to_string())
        .collect()
}

#[test]
fn a_folder_is_read_with_its_subfolders_sorted_by_path() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "rules/b/P02.yaml", "id: P02\n");
    write(dir.path(), "rules/a/deep/P01.yml", "id: P01\n");
    write(dir.path(), "rules/P03.yaml", "id: P03\n");
    assert_eq!(
        origins(dir.path(), &["rules"]),
        ["rules/P03.yaml", "rules/a/deep/P01.yml", "rules/b/P02.yaml"]
    );
}

#[test]
fn only_yaml_and_yml_files_are_read() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "rules/P01.yaml", "id: P01\n");
    write(dir.path(), "rules/README.md", "# notes\n");
    write(dir.path(), "rules/P02.yaml.bak", "id: P02\n");
    assert_eq!(origins(dir.path(), &["rules"]), ["rules/P01.yaml"]);
}

#[test]
fn a_path_to_a_file_reads_that_file() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "rules/P01.yaml", "id: P01\n");
    write(dir.path(), "rules/P02.yaml", "id: P02\n");
    assert_eq!(
        origins(dir.path(), &["rules/P02.yaml"]),
        ["rules/P02.yaml"]
    );
}

#[test]
fn the_paths_are_read_in_their_order() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "b/Q01.yaml", "id: Q01\n");
    write(dir.path(), "a/P01.yaml", "id: P01\n");
    assert_eq!(
        origins(dir.path(), &["b", "a"]),
        ["b/Q01.yaml", "a/P01.yaml"]
    );
}

#[test]
fn the_origin_keeps_the_rule_path_as_written() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "rules/team/P01.yaml", "id: P01\n");
    assert_eq!(
        origins(dir.path(), &["./rules/"]),
        ["./rules/team/P01.yaml"]
    );
}

#[test]
fn each_file_is_parsed() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "rules/P01.yaml", "id: P01\n");
    let files = FsRuleFiles::new()
        .files(dir.path(), &["rules".to_owned()])
        .unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].origin, Origin::RuleFile("rules/P01.yaml".into()));
    assert_eq!(files[0].tree.child("id"), Some(&Value::Str("P01".into())));
}

#[test]
fn a_missing_rule_path_fails() {
    let dir = tempfile::tempdir().unwrap();
    let error = FsRuleFiles::new()
        .files(dir.path(), &["rules/missing".to_owned()])
        .unwrap_err();
    assert!(
        matches!(error, ConfigError::RulePathNotFound { ref path, .. } if path == "rules/missing"),
        "{error:?}"
    );
}

#[test]
fn a_file_that_is_not_yaml_fails_with_its_path() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "rules/P01.yaml", "id: [P01\n");
    let error = FsRuleFiles::new()
        .files(dir.path(), &["rules".to_owned()])
        .unwrap_err();
    assert!(
        matches!(error, ConfigError::Parse { ref origin, .. } if origin.to_string() == "rules/P01.yaml"),
        "{error:?}"
    );
}
