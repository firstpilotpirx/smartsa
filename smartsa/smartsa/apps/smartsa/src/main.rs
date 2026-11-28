//! The smartsa binary: wires the command line to the settings and the real process.

use std::io::IsTerminal;
use std::sync::Arc;

use command_line::{CliIo, GatewaySettingsSource, RunCheck, run};
use config_loader::ConfigLoaderConfig;

fn main() -> std::process::ExitCode {
    let settings = GatewaySettingsSource::new(ConfigLoaderConfig::real_gateway());
    let use_case = RunCheck::new(Arc::new(settings));
    let mut io = CliIo {
        cwd: std::env::current_dir().unwrap_or_default(),
        env: std::env::vars().collect(),
        stdin: Box::new(std::io::stdin()),
        stdout: Box::new(std::io::stdout()),
        stderr: Box::new(std::io::stderr()),
        stderr_is_terminal: std::io::stderr().is_terminal(),
    };
    let exit = run(std::env::args_os().collect(), &mut io, &use_case);
    std::process::ExitCode::from(exit.code())
}
