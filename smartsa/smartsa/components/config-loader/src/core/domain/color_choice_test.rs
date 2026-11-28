use super::ColorChoice;

#[test]
fn each_value_reads_as_the_file_writes_it() {
    let texts: Vec<&str> = ColorChoice::ALL.iter().map(|v| v.as_str()).collect();
    assert_eq!(texts, ["auto", "always", "never"]);
}

#[test]
fn parse_reads_each_allowed_text_back() {
    for value in ColorChoice::ALL {
        assert_eq!(ColorChoice::parse(value.as_str()), Some(value));
    }
}

#[test]
fn parse_refuses_any_other_text() {
    assert_eq!(ColorChoice::parse("sometimes"), None);
}

#[test]
fn allowed_lists_every_text_in_order() {
    assert_eq!(ColorChoice::allowed(), ["auto", "always", "never"]);
}
