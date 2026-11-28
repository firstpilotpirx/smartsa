use super::Secret;

#[test]
fn debug_never_shows_the_value() {
    let secret = Secret::new("fake-key-123".into());
    assert_eq!(format!("{secret:?}"), "***");
    assert_eq!(format!("{secret:#?}"), "***");
}

#[test]
fn expose_gives_the_value() {
    let secret = Secret::new("fake-key-123".into());
    assert_eq!(secret.expose(), "fake-key-123");
}
