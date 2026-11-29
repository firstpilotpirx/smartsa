//! Rule checker: asks the LLM one yes/no question per piece + rule pair and
//! keeps only the answers that hold up.
//!
//! Other components use only the gateway types re-exported here. The modules
//! are public for this crate's own integration tests.

#[doc(hidden)]
pub mod adapters;
#[doc(hidden)]
pub mod core;

pub use adapters::primary::check::gateway::check_error::CheckError;
pub use adapters::primary::check::gateway::check_gateway::CheckGateway;
pub use adapters::primary::check::gateway::check_request::{
    CacheSettings, CheckRequest, LlmSettings,
};
pub use adapters::primary::check::gateway::check_result::CheckResult;
pub use core::application::check_pairs::{CallOutcome, PairCall};
pub use core::domain::check_pair::CheckPair;
pub use core::domain::example::{Example, Verdict};
pub use core::domain::finding::{Finding, PairPlace};
pub use core::domain::piece_input::PieceInput;
pub use core::domain::rule_input::RuleInput;
pub use core::domain::severity::Severity;
