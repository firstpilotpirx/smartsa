use std::sync::Arc;

use super::changed_code::ChangedCode;
use super::code_cutting::CodeCutting;
use super::pair_checking::PairChecking;
use super::reporting::Reporting;
use super::rule_selection::RuleSelection;

/// The ports a run calls, in order: the dry run stops after the selection.
#[derive(Clone)]
pub struct RunPorts {
    pub changed: Arc<dyn ChangedCode>,
    pub cutting: Arc<dyn CodeCutting>,
    pub selection: Arc<dyn RuleSelection>,
    pub checking: Arc<dyn PairChecking>,
    pub reporting: Arc<dyn Reporting>,
}
