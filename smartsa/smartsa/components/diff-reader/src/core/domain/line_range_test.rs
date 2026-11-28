use super::LineRange;

fn lines(start: u32, count: u32) -> Vec<u32> {
    LineRange::from_hunk(start, count).lines().collect()
}

#[test]
fn a_hunk_of_three_lines_holds_the_three_lines() {
    assert_eq!(lines(4, 3), [4, 5, 6]);
}

#[test]
fn a_hunk_of_one_line_holds_that_line() {
    assert_eq!(lines(21, 1), [21]);
}

#[test]
fn a_removal_marks_the_line_above_it() {
    assert_eq!(lines(6, 0), [6]);
}

#[test]
fn a_removal_at_the_top_of_the_file_marks_line_one() {
    assert_eq!(lines(0, 0), [1]);
}
