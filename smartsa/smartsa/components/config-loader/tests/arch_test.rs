//! Domain purity of this crate's `src/core/` (rules in `arch/core_purity.rs`).

#[path = "../../../arch/core_purity.rs"]
mod core_purity;

use std::path::Path;

#[test]
fn core_imports_no_framework_decoder_colour_or_process() -> std::io::Result<()> {
    let violations = core_purity::core_violations(Path::new(env!("CARGO_MANIFEST_DIR")))?;
    assert!(
        violations.is_empty(),
        "core files import banned paths:\n{}",
        violations.join("\n")
    );
    Ok(())
}
