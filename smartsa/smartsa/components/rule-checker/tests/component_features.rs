//! Component scenarios of the rule-check capability: the real core with an
//! in-memory model, cache and clock.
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

use steps::world::CheckWorld;

features_main!(CheckWorld, "component");
