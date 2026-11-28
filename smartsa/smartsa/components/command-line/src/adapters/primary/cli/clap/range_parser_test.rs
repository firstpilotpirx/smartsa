use super::parse_range;

#[test]
fn two_refs_joined_by_two_dots_are_a_range() {
    assert_eq!(
        parse_range("v0.1.0..v0.2.0"),
        Ok(("v0.1.0".to_owned(), "v0.2.0".to_owned()))
    );
}

#[test]
fn branch_names_with_slashes_are_refs() {
    assert_eq!(
        parse_range("main..feature/x"),
        Ok(("main".to_owned(), "feature/x".to_owned()))
    );
}

#[test]
fn text_that_is_not_two_refs_says_how_a_range_is_written() {
    for text in ["main", "..main", "main..", "a...b", "", ".."] {
        let error = parse_range(text).err().unwrap_or_default();
        assert!(error.contains("<a>..<b>"), "{text:?} gave {error:?}");
    }
}
