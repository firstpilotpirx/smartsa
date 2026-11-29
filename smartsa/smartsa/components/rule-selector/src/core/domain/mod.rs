pub mod compiled_rule;
pub mod compiled_set;
pub mod decision;
pub mod detector_result;
pub mod line_limit;
pub mod pair;
pub mod pattern;
pub mod pattern_error;
pub mod piece;
pub mod piece_form;

#[cfg(test)]
#[allow(
    clippy::must_use_candidate,
    reason = "test-only sample builders; a must_use mark adds nothing to tests"
)]
pub mod test_fixtures;
