//! Code cutter: changed code cut into pieces at four scopes (diff, method,
//! class, file), plus change pieces, for Java, Go, Rust, Python and
//! TypeScript.
//!
//! Other components use only the gateway types re-exported here. The modules
//! are public for this crate's own integration tests.

#[doc(hidden)]
pub mod adapters;
mod code_cutter_config;
#[doc(hidden)]
pub mod core;

pub use adapters::primary::cut::gateway::cut_gateway::CutGateway;
pub use adapters::primary::cut::gateway::piece_view::{BeforeCodeView, PieceView, ShortFormView};
pub use adapters::primary::cut::gateway::source_file::SourceFile;
pub use code_cutter_config::CodeCutterConfig;
