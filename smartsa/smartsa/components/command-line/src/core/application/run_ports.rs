use std::sync::Arc;

use super::changed_code::ChangedCode;
use super::code_cutting::CodeCutting;
use super::pair_checking::PairChecking;
use super::pair_files::PairFiles;
use super::reporting::Reporting;
use super::rule_selection::RuleSelection;
use super::stats_log::StatsLog;

/// The ports a run calls, in order: the dry run stops after the selection
/// and the pairing; a check run keeps its stats after the report.
#[derive(Clone)]
pub struct RunPorts {
    pub changed: Arc<dyn ChangedCode>,
    pub cutting: Arc<dyn CodeCutting>,
    pub selection: Arc<dyn RuleSelection>,
    pub pair_files: Arc<dyn PairFiles>,
    pub checking: Arc<dyn PairChecking>,
    pub reporting: Arc<dyn Reporting>,
    pub stats: Arc<dyn StatsLog>,
}
