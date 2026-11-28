//! Component scenarios of the report capability: the gateway with its real
//! writers, fed with ready findings, writing into a byte buffer.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    reason = "test code: a failed step is a panic"
)]
#![allow(
    clippy::needless_pass_by_value,
    reason = "cucumber step parameters are owned values"
)]

mod steps;

use cucumber::World as _;
use steps::world::{Level, ReportWorld};

/// The infra this target runs the scenarios on.
pub const LEVEL: Level = Level::Component;

const FEATURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/features/component");

fn main() {
    futures::executor::block_on(
        ReportWorld::cucumber().filter_run_and_exit(FEATURES, |_, _, scenario| {
            !scenario.tags.iter().any(|t| t == "wip")
        }),
    );
}
