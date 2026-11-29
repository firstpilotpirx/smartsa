//! Diff reader: the changed files and lines of each check mode, with the text
//! of the version the mode checks.
//!
//! Other components use only the gateway types re-exported here. The modules
//! are public for this crate's own integration tests.

#[doc(hidden)]
pub mod adapters;
#[doc(hidden)]
pub mod core;
mod diff_reader_config;

pub use adapters::primary::diff::gateway::changed_file_view::{ChangedFileView, ChangedFilesView};
pub use adapters::primary::diff::gateway::diff_error::DiffError;
pub use adapters::primary::diff::gateway::diff_gateway::DiffGateway;
pub use adapters::primary::diff::gateway::diff_mode_spec::DiffModeSpec;
pub use adapters::primary::diff::gateway::diff_request::DiffRequest;
pub use diff_reader_config::DiffReaderConfig;
