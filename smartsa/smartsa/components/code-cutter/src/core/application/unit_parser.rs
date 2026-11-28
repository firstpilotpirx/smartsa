use crate::core::domain::code_unit::CodeUnit;
use crate::core::domain::language::Language;

/// Finds the method and class units of a file's text.
pub trait UnitParser: Send + Sync {
    /// Every method and class unit of `text` in document order, outer units
    /// before the units they hold. A text that does not parse cleanly still
    /// gives the units found.
    fn units(&self, language: Language, text: &str) -> Vec<CodeUnit>;
}
