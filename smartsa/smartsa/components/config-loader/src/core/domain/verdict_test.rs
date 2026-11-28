use super::Verdict;

#[test]
fn parse_reads_each_allowed_text_back() {
    for value in Verdict::ALL {
        assert_eq!(Verdict::parse(value.as_str()), Some(value));
    }
    assert_eq!(Verdict::parse("maybe"), None);
}

#[test]
fn allowed_lists_violation_and_ok() {
    assert_eq!(Verdict::allowed(), ["violation", "ok"]);
}
