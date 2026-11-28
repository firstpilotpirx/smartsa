use super::LineLimit;

#[test]
fn min_at_most_max_is_ordered() {
    assert!(LineLimit { min: 3, max: 120 }.is_ordered());
    assert!(LineLimit { min: 5, max: 5 }.is_ordered());
}

#[test]
fn min_above_max_is_not_ordered() {
    assert!(!LineLimit { min: 121, max: 120 }.is_ordered());
}
