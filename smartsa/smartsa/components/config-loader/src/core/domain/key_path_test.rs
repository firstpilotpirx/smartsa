use super::KeyPath;

#[test]
fn keys_join_with_dots() {
    let path = KeyPath::root().key("settings").key("lines").key("max");
    assert_eq!(path.to_string(), "settings.lines.max");
}

#[test]
fn an_index_follows_its_list_without_a_dot() {
    let path = KeyPath::root()
        .key("rules")
        .key("N01")
        .key("language_sets")
        .index(0)
        .key("paths");
    assert_eq!(path.to_string(), "rules.N01.language_sets[0].paths");
}

#[test]
fn parse_reads_what_display_writes() {
    let text = "rules.N01.language_sets[1].examples[0].verdict";
    let path = KeyPath::parse(text);
    assert_eq!(path.map(|p| p.to_string()), Some(text.to_owned()));
}

#[test]
fn parse_refuses_an_empty_segment_or_a_bad_index() {
    assert_eq!(KeyPath::parse("settings..model"), None);
    assert_eq!(KeyPath::parse(""), None);
    assert_eq!(KeyPath::parse("rules.N01.language_sets[x]"), None);
}

#[test]
fn parent_drops_the_last_segment() {
    let path = KeyPath::parse("rules.N01.severity");
    let parent = path.and_then(|p| p.parent());
    assert_eq!(parent.map(|p| p.to_string()), Some("rules.N01".to_owned()));
    assert_eq!(KeyPath::root().parent(), None);
}

#[test]
fn starts_with_matches_whole_segments() {
    let path = KeyPath::root().key("rules").key("N01").key("name");
    assert!(path.starts_with(&KeyPath::root().key("rules").key("N01")));
    assert!(path.starts_with(&path));
    assert!(!path.starts_with(&KeyPath::root().key("rules").key("N0")));
}
