//! The `main` of every cucumber target: runs the `.feature` files of one test
//! level, leaving out scenarios tagged `@wip`. Shared by the `*_features.rs`
//! targets of every component crate.

/// Defines `main` for the world `$world` over `tests/features/<$level>`.
#[macro_export]
macro_rules! features_main {
    ($world:ty, $level:literal) => {
        fn main() {
            use cucumber::World as _;
            let features = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/features/", $level);
            futures::executor::block_on(
                <$world>::cucumber().filter_run_and_exit(features, |_, _, scenario| {
                    !scenario.tags.iter().any(|t| t == "wip")
                }),
            );
        }
    };
}
