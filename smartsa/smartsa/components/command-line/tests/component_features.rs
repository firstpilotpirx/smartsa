//! Component scenarios of the lint-cli capability: the clap adapter called
//! in process with the real check run and a fake settings source.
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
use steps::world::{CliWorld, Level};

/// How this target runs the command line.
pub const LEVEL: Level = Level::Component;

const FEATURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/features/component");

fn main() {
    futures::executor::block_on(
        CliWorld::cucumber().filter_run_and_exit(FEATURES, |_, _, scenario| {
            !scenario.tags.iter().any(|t| t == "wip")
        }),
    );
}
