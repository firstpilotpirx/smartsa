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

#[test]
fn core_imports_no_parser() -> std::io::Result<()> {
    let core = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/core");
    let mut stack = vec![core];
    let mut found = Vec::new();
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                stack.push(path);
            } else if std::fs::read_to_string(&path)?.contains("tree_sitter") {
                found.push(path.display().to_string());
            }
        }
    }
    assert!(
        found.is_empty(),
        "core files use tree-sitter:\n{}",
        found.join("\n")
    );
    Ok(())
}
