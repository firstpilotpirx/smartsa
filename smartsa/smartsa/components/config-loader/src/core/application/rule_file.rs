use crate::core::domain::origin::Origin;
use crate::core::domain::value::Value;

/// One rule file: where it came from and its parsed tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleFile {
    pub origin: Origin,
    pub tree: Value,
}
