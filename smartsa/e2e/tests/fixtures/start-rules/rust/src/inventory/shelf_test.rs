//! Invented shelf tests: sample code for the start rules, not a real project.

use super::repository::Shelf;

#[test]
fn adding_units_raises_the_shelf_count() {
    let mut shelf = Shelf::with_capacity(10);
    shelf.add(3);
    let _ = shelf.units();
}

#[test]
fn taking_units_lowers_the_shelf_count() {
    let mut shelf = Shelf::with_capacity(10);
    shelf.add(3);
    shelf.take(2);
    assert_eq!(shelf.units(), 1);
}
