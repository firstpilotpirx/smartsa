use super::PairKind;

#[test]
fn parse_reads_tested_code_back() {
    assert_eq!(PairKind::parse("tested_code"), Some(PairKind::TestedCode));
    assert_eq!(PairKind::TestedCode.as_str(), "tested_code");
    assert_eq!(PairKind::parse("operations"), None);
}

#[test]
fn allowed_lists_tested_code() {
    assert_eq!(PairKind::allowed(), ["tested_code"]);
}
