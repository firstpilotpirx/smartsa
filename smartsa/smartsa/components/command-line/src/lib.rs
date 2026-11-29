//! The smartsa command line: modes, flags, the check run and the error output.

#[doc(hidden)]
pub mod adapters;
#[doc(hidden)]
pub mod core;
#[cfg(feature = "test-bins")]
#[doc(hidden)]
pub mod test_support;

pub use adapters::primary::cli::clap::cli_io::CliIo;
pub use adapters::primary::cli::clap::run::run;
pub use adapters::secondary::check::gateway::gateway_pair_checking::GatewayPairChecking;
pub use adapters::secondary::cut::gateway::gateway_code_cutting::GatewayCodeCutting;
pub use adapters::secondary::diff::gateway::gateway_changed_code::GatewayChangedCode;
pub use adapters::secondary::diff::gateway::gateway_working_tree::GatewayWorkingTree;
pub use adapters::secondary::report::gateway::gateway_reporting::GatewayReporting;
pub use adapters::secondary::select::gateway::gateway_rule_selection::GatewayRuleSelection;
pub use adapters::secondary::settings::gateway::gateway_settings_source::GatewaySettingsSource;
pub use adapters::secondary::stats::jsonl::json_lines_stats_log::JsonLinesStatsLog;
pub use core::application::check_run::CheckRun;
pub use core::application::run_check::RunCheck;
pub use core::application::run_ports::RunPorts;
pub use core::domain::exit_code::ExitCode;
