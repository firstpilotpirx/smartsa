use super::file_diff::Hunk;

/// The text before a diff, rebuilt from the checked text `text`: the
/// new-side lines of each hunk are put back as its old-side lines. A hunk
/// with no new-side line puts its old lines after the line `new_start`.
#[must_use]
pub fn rebuild(text: &str, hunks: &[Hunk]) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut old = String::with_capacity(text.len());
    let mut next = 0;
    for hunk in hunks {
        let start = index(hunk.new_start, hunk.new_count).clamp(next, lines.len());
        lines[next..start]
            .iter()
            .for_each(|line| old.push_str(line));
        for line in &hunk.old_lines {
            old.push_str(line);
            old.push('\n');
        }
        next = start
            .saturating_add(to_usize(hunk.new_count))
            .min(lines.len());
    }
    lines[next..].iter().for_each(|line| old.push_str(line));
    old
}

/// The 0-based index of a hunk's first new-side line; for a hunk with none,
/// the index after the line `start`.
fn index(start: u32, count: u32) -> usize {
    if count == 0 {
        to_usize(start)
    } else {
        to_usize(start.saturating_sub(1))
    }
}

fn to_usize(value: u32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

#[cfg(test)]
#[path = "old_text_test.rs"]
mod old_text_test;
