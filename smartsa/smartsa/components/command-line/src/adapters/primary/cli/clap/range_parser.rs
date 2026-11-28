/// Parses a range `<a>..<b>` into its two refs; the error says how a range is written.
///
/// # Errors
///
/// When the text is not two refs joined by two dots.
pub fn parse_range(text: &str) -> Result<(String, String), String> {
    let is_ref = |part: &str| !part.is_empty() && !part.starts_with('.') && !part.ends_with('.');
    match text.split_once(RANGE_DOTS) {
        Some((from, to)) if is_ref(from) && is_ref(to) => Ok((from.to_owned(), to.to_owned())),
        _ => Err(RANGE_HELP.to_owned()),
    }
}

const RANGE_DOTS: &str = "..";
const RANGE_HELP: &str = "write a range as <a>..<b>, e.g. main..feature";

#[cfg(test)]
#[path = "range_parser_test.rs"]
mod range_parser_test;
