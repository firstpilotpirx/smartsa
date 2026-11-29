//! The smartsa binary: wires the command line to the settings, the diff
//! reader, the code cutter, the rule selector, the rule checker, the report
//! writer and the real process.

use std::io::IsTerminal;
use std::sync::Arc;

use code_cutter::CodeCutterConfig;
use command_line::{
    CliIo, GatewayChangedCode, GatewayCodeCutting, GatewayPairChecking, GatewayReporting,
    GatewayRuleSelection, GatewaySettingsSource, GatewayWorkingTree, JsonLinesStatsLog, RunCheck,
    RunPorts, run,
};
use config_loader::ConfigLoaderConfig;
use diff_reader::DiffReaderConfig;

fn main() -> std::process::ExitCode {
    let settings = GatewaySettingsSource::new(ConfigLoaderConfig::real_gateway());
    let ports = RunPorts {
        changed: Arc::new(GatewayChangedCode::new(DiffReaderConfig::gateway())),
        cutting: Arc::new(GatewayCodeCutting::new(CodeCutterConfig::gateway())),
        selection: Arc::new(GatewayRuleSelection::new()),
        working_tree: Arc::new(GatewayWorkingTree::new(DiffReaderConfig::gateway())),
        checking: Arc::new(GatewayPairChecking::new()),
        reporting: Arc::new(GatewayReporting::new()),
        stats: Arc::new(JsonLinesStatsLog::new()),
    };
    let use_case = RunCheck::new(Arc::new(settings), ports);
    let mut io = CliIo {
        cwd: std::env::current_dir().unwrap_or_default(),
        env: std::env::vars().collect(),
        stdin: Box::new(std::io::stdin()),
        stdout: Box::new(std::io::stdout()),
        stderr: Box::new(std::io::stderr()),
        stderr_is_terminal: std::io::stderr().is_terminal(),
        stdout_is_terminal: std::io::stdout().is_terminal(),
    };
    let exit = run(std::env::args_os().collect(), &mut io, &use_case);
    std::process::ExitCode::from(exit.code())
}
