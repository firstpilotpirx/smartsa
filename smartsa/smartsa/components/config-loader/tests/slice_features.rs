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

#[macro_use]
#[path = "../../../test-support/features_main.rs"]
mod features_main;

use steps::world::{Level, SettingsWorld};

/// The infra this target runs the scenarios on.
pub const LEVEL: Level = Level::Slice;

features_main!(SettingsWorld, "slice");
