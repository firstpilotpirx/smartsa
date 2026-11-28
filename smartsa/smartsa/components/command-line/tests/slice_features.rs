//! Slice scenarios of the lint-cli capability: the `cli_slice` binary run
//! as a process — clap, the real check run and core — over a fake settings
//! source fed from a fixture.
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

#[macro_use]
#[path = "../../../test-support/features_main.rs"]
mod features_main;

use steps::world::{CliWorld, Level};

/// How this target runs the command line.
pub const LEVEL: Level = Level::Slice;

features_main!(CliWorld, "slice");
