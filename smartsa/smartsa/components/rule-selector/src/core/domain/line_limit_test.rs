use super::LineLimit;

const LIMIT: LineLimit = LineLimit { min: 3, max: 120 };

#[test]
fn both_bounds_are_inside() {
    assert!(LIMIT.holds(3));
    assert!(LIMIT.holds(120));
    assert!(LIMIT.holds(40));
}

#[test]
fn a_count_beyond_a_bound_is_outside() {
    assert!(!LIMIT.holds(2));
    assert!(!LIMIT.holds(121));
}
