use crate::core::domain::code_unit::CodeUnit;
use crate::core::domain::language::Language;

/// Finds the method and class units of a file's text.
pub trait UnitParser: Send + Sync {
    /// Every method and class unit of `text` in document order, outer units
    /// before the units they hold. A text that does not parse cleanly still
    /// gives the units found.
    fn units(&self, language: Language, text: &str) -> Vec<CodeUnit>;

    /// The package `text` declares (a Java package declaration, a Go package
    /// clause); empty when it declares none or the language has no such
    /// declaration.
    fn package(&self, language: Language, text: &str) -> String;

    /// The line, 1-based, of the package declaration (Java) or package clause
    /// (Go) of `text`; `None` when it has none or the language has no such
    /// line.
    fn package_line(&self, language: Language, text: &str) -> Option<u32>;
}
