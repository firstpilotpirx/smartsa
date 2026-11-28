//! Domain purity of this crate's `src/core/` (rules in `arch/core_purity.rs`).

#[macro_use]
#[path = "../../../arch/core_purity.rs"]
mod core_purity;

core_purity_test!();

#[test]
fn core_imports_no_parser() -> std::io::Result<()> {
    let crate_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let found = core_purity::core_files_holding(crate_dir, "tree_sitter")?;
    assert!(
        found.is_empty(),
        "core files use tree-sitter:\n{}",
        found.join("\n")
    );
    Ok(())
}
