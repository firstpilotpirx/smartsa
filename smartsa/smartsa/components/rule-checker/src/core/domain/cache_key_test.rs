use super::CacheKey;

#[test]
fn the_same_parts_give_the_same_key() {
    let key = CacheKey::new("prompt", "qwen", "0.1", 1);
    assert_eq!(key, CacheKey::new("prompt", "qwen", "0.1", 1));
    assert_eq!(key.as_str().len(), 64);
    assert!(key.as_str().chars().all(|c| c.is_ascii_hexdigit()));
}

#[test]
fn every_part_changes_the_key() {
    let key = CacheKey::new("prompt", "qwen", "0.1", 1);
    assert_ne!(key, CacheKey::new("prompt!", "qwen", "0.1", 1));
    assert_ne!(key, CacheKey::new("prompt", "llama", "0.1", 1));
    assert_ne!(key, CacheKey::new("prompt", "qwen", "0.2", 1));
    assert_ne!(key, CacheKey::new("prompt", "qwen", "0.1", 3));
}

#[test]
fn moving_bytes_between_parts_changes_the_key() {
    assert_ne!(
        CacheKey::new("ab", "c", "0.1", 1),
        CacheKey::new("a", "bc", "0.1", 1)
    );
}
