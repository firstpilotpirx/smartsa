use super::Origin;

#[test]
fn default_reads_default() {
    assert_eq!(Origin::Default.to_string(), "default");
}

#[test]
fn file_reads_the_path_as_given() {
    assert_eq!(
        Origin::File("conf/other.yaml".into()).to_string(),
        "conf/other.yaml"
    );
}

#[test]
fn env_names_the_variable() {
    assert_eq!(
        Origin::Env("SMARTSA_BASE".into()).to_string(),
        "env SMARTSA_BASE"
    );
}

#[test]
fn built_in_rule_names_its_file() {
    assert_eq!(
        Origin::BuiltInRule("N01.yaml".into()).to_string(),
        "built-in N01.yaml"
    );
}

#[test]
fn rule_file_reads_the_path_as_given() {
    assert_eq!(
        Origin::RuleFile("rules/team/P01.yaml".into()).to_string(),
        "rules/team/P01.yaml"
    );
}

#[test]
fn flag_names_the_flag() {
    assert_eq!(
        Origin::Flag("--llm-retries".into()).to_string(),
        "flag --llm-retries"
    );
}
