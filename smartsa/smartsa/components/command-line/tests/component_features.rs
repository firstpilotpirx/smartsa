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

#[macro_use]
#[path = "../../../test-support/features_main.rs"]
mod features_main;

use steps::world::{CliWorld, Level};

/// How this target runs the command line.
pub const LEVEL: Level = Level::Component;

features_main!(CliWorld, "component");
