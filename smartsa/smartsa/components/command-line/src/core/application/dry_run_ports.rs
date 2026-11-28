use std::sync::Arc;

use super::changed_code::ChangedCode;
use super::code_cutting::CodeCutting;
use super::rule_selection::RuleSelection;

/// The three ports a dry run calls, in order.
#[derive(Clone)]
pub struct DryRunPorts {
    pub changed: Arc<dyn ChangedCode>,
    pub cutting: Arc<dyn CodeCutting>,
    pub selection: Arc<dyn RuleSelection>,
}
