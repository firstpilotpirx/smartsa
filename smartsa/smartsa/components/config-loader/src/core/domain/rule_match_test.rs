use super::{NoMatch, is_rule_id, turned_on};

fn ids(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

fn available() -> Vec<String> {
    ids(&["N01", "N02", "D01", "P01", "P011", "P02", "TEAM12"])
}

#[test]
fn an_id_is_capital_letters_and_two_or_more_digits() {
    for id in ["N01", "TEAM12", "P011"] {
        assert!(is_rule_id(id), "{id} is an id");
    }
    for id in ["N1", "n01", "01", "N01a", "N-01", ""] {
        assert!(!is_rule_id(id), "{id} is no id");
    }
}

#[test]
fn a_full_id_turns_on_only_that_rule() {
    assert_eq!(
        turned_on(&available(), &ids(&["P01"]), &[]),
        Ok(ids(&["P01"]))
    );
}

#[test]
fn a_prefix_turns_on_every_rule_that_starts_with_it() {
    assert_eq!(
        turned_on(&available(), &ids(&["N"]), &[]),
        Ok(ids(&["N01", "N02"]))
    );
    assert_eq!(
        turned_on(&available(), &ids(&["N0"]), &[]),
        Ok(ids(&["N01", "N02"]))
    );
}

#[test]
fn the_rules_on_keep_the_available_order() {
    assert_eq!(
        turned_on(&available(), &ids(&["P02", "D01", "N01"]), &[]),
        Ok(ids(&["N01", "D01", "P02"]))
    );
}

#[test]
fn an_entry_that_selects_nothing_fails() {
    assert_eq!(
        turned_on(&available(), &ids(&["N01", "X99"]), &[]),
        Err(NoMatch::On("X99".into()))
    );
}

#[test]
fn a_skipped_id_or_prefix_is_turned_off() {
    assert_eq!(
        turned_on(&available(), &ids(&["N", "P"]), &ids(&["N02", "P0"])),
        Ok(ids(&["N01"]))
    );
}

#[test]
fn a_skip_entry_that_selects_no_available_rule_fails() {
    assert_eq!(
        turned_on(&available(), &ids(&["N01"]), &ids(&["X"])),
        Err(NoMatch::Skip("X".into()))
    );
}

#[test]
fn a_skip_entry_may_name_a_rule_that_is_not_on() {
    assert_eq!(
        turned_on(&available(), &ids(&["N01"]), &ids(&["D01"])),
        Ok(ids(&["N01"]))
    );
}
