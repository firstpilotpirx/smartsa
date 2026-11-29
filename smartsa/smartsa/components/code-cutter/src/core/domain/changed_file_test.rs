use super::ChangedFile;

fn file(changed_lines: Vec<u32>, whole_file: bool) -> ChangedFile {
    ChangedFile {
        path: "src/shop/cart.py".into(),
        text: "a\nb\nc\nd\n".into(),
        changed_lines,
        whole_file,
        before_text: None,
        message: None,
    }
}

#[test]
fn the_line_count_is_the_number_of_text_lines() {
    assert_eq!(file(vec![], false).line_count(), 4);
    let no_end = ChangedFile {
        text: "a\nb".into(),
        ..file(vec![], false)
    };
    assert_eq!(no_end.line_count(), 2);
}

#[test]
fn changed_lines_come_in_order_once_and_within_the_text() {
    assert_eq!(file(vec![3, 1, 3, 9, 0], false).changed(), [1, 3]);
}

#[test]
fn a_whole_file_has_every_line_changed() {
    assert_eq!(file(vec![2], true).changed(), [1, 2, 3, 4]);
}

#[test]
fn the_base_name_is_the_last_part_of_the_path() {
    assert_eq!(file(vec![], false).base_name(), "cart.py");
    let top = ChangedFile {
        path: "cart.py".into(),
        ..file(vec![], false)
    };
    assert_eq!(top.base_name(), "cart.py");
}

#[test]
fn the_lines_text_joins_the_lines_of_the_range() {
    assert_eq!(file(vec![], false).lines_text(2, 3), "b\nc");
    assert_eq!(file(vec![], false).lines_text(4, 4), "d");
}
