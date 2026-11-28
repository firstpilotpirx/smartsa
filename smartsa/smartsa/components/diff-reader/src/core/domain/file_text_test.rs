use super::decode;

#[test]
fn utf8_text_is_kept() {
    assert_eq!(
        decode(b"fn run() {}\n".to_vec()).as_deref(),
        Some("fn run() {}\n")
    );
}

#[test]
fn text_with_a_nul_byte_is_binary() {
    assert_eq!(decode(b"PNG\0data".to_vec()), None);
}

#[test]
fn bytes_that_are_not_utf8_are_binary() {
    assert_eq!(decode(vec![0xff, 0xfe, b'a']), None);
}
