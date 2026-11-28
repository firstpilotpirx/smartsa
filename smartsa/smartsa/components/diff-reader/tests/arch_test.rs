//! Domain purity of this crate's `src/core/` (rules in `arch/core_purity.rs`).

#[macro_use]
#[path = "../../../arch/core_purity.rs"]
mod core_purity;

core_purity_test!();
