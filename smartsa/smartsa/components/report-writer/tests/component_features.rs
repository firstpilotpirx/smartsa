//! Component scenarios of the report capability: the gateway with its real writers.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::needless_pass_by_value,
    reason = "test code: a failed step is a panic; cucumber steps take owned values"
)]

mod steps;

/// The infra this target runs the scenarios on.
pub const LEVEL: steps::world::Level = steps::world::Level::Component;

fn main() {
    steps::run("component");
}
