use super::{CodeUnit, UnitKind};

fn unit(start_line: u32, end_line: u32, start_byte: usize, end_byte: usize) -> CodeUnit {
    CodeUnit {
        kind: UnitKind::Method,
        node_kind: "function_item".into(),
        name: "run".into(),
        start_line,
        end_line,
        start_byte,
        end_byte,
        signature: String::new(),
        receiver: String::new(),
        header_line: 0,
        member_lines: Vec::new(),
    }
}

#[test]
fn a_unit_holds_a_unit_inside_its_node() {
    assert!(unit(1, 9, 0, 200).holds(&unit(3, 5, 40, 90)));
}

#[test]
fn a_unit_does_not_hold_a_unit_outside_its_node() {
    assert!(!unit(3, 5, 40, 90).holds(&unit(1, 9, 0, 200)));
    assert!(!unit(1, 2, 0, 30).holds(&unit(4, 5, 50, 90)));
}

#[test]
fn a_unit_does_not_hold_a_unit_of_the_same_node() {
    assert!(!unit(1, 9, 0, 200).holds(&unit(1, 9, 0, 200)));
}

#[test]
fn the_size_is_the_byte_length_of_the_node() {
    assert_eq!(unit(3, 5, 40, 90).size(), 50);
}

#[test]
fn a_unit_holds_its_first_and_last_line() {
    let run = unit(3, 5, 40, 90);
    assert!(run.holds_line(3));
    assert!(run.holds_line(5));
    assert!(!run.holds_line(2));
    assert!(!run.holds_line(6));
}
