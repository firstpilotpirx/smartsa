//! Slice scenarios of the settings capability: the gateway, the real loader
//! and decoder, layers over in-memory file text and an env map.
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
use steps::world::{Level, SettingsWorld};

/// The infra this target runs the scenarios on.
pub const LEVEL: Level = Level::Slice;

const FEATURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/features/slice");

fn main() {
    futures::executor::block_on(
        SettingsWorld::cucumber().filter_run_and_exit(FEATURES, |_, _, scenario| {
            !scenario.tags.iter().any(|t| t == "wip")
        }),
    );
}
