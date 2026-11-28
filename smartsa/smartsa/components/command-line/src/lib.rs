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
pub use adapters::secondary::settings::gateway::gateway_settings_source::GatewaySettingsSource;
pub use core::application::check_run::CheckRun;
pub use core::application::run_check::RunCheck;
pub use core::domain::exit_code::ExitCode;
