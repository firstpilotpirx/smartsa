pub mod report;
pub mod world;

use cucumber::World as _;

/// Runs the scenarios under `tests/features/<folder>`, skipping `@wip` ones.
pub fn run(folder: &str) {
    let features = format!("{}/tests/features/{folder}", env!("CARGO_MANIFEST_DIR"));
    futures::executor::block_on(
        world::ReportWorld::cucumber().filter_run_and_exit(features, |_, _, scenario| {
            !scenario.tags.iter().any(|t| t == "wip")
        }),
    );
}
