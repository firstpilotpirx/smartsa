//! Report writer: the text report of a finished check, its progress bar and
//! the exit code by the failure level.
//!
//! Other components use only the gateway types re-exported here. The modules
//! are public for this crate's own integration tests.

#[doc(hidden)]
pub mod adapters;
#[doc(hidden)]
pub mod core;

pub use adapters::primary::report::gateway::progress_handle::ProgressHandle;
pub use adapters::primary::report::gateway::report_gateway::ReportGateway;
pub use adapters::primary::report::gateway::report_request::ReportRequest;
pub use core::domain::call::{Call, CallOutcome};
pub use core::domain::color_choice::ColorChoice;
pub use core::domain::fail_on::FailOn;
pub use core::domain::finding::{Finding, PairPlace};
pub use core::domain::report_exit::ReportExit;
pub use core::domain::run_counts::RunCounts;
pub use core::domain::run_facts::RunFacts;
pub use core::domain::severity::Severity;
pub use core::domain::verbosity::Verbosity;
