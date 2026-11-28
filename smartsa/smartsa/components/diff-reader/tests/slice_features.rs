//! Slice scenarios of the code-pieces capability for the diff reader: the
//! gateway and the real core over a fake diff source and fake file text.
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
use steps::world::DiffWorld;

const FEATURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/features/slice");

fn main() {
    futures::executor::block_on(
        DiffWorld::cucumber().filter_run_and_exit(FEATURES, |_, _, scenario| {
            !scenario.tags.iter().any(|t| t == "wip")
        }),
    );
}
