//! Cucumber entry point of the smartsa E2E suite.
//!
//! Runs the binary named by `SUT_BIN`; takes cucumber's own CLI arguments
//! (`--tags`, `--name`).
// With `harness = false` clippy does not see this crate as test code, so the
// test-only allowances of clippy.toml do not reach it: a failed step panics by design.
#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "test code: a failed step is a panic"
)]
#![allow(
    clippy::needless_pass_by_value,
    reason = "cucumber step parameters are owned values"
)]

mod steps;

use cucumber::World as _;
use steps::world::E2eWorld;

const FEATURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/features");

fn main() {
    futures::executor::block_on(E2eWorld::cucumber().run_and_exit(FEATURES));
}
