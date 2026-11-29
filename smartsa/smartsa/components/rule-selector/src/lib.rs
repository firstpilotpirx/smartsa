//! Rule selector: for each piece of code, the rules whose filters all pass.
//!
//! Other components use only the gateway types re-exported here. The modules
//! are public for this crate's own integration tests.

#[doc(hidden)]
pub mod adapters;
#[doc(hidden)]
pub mod core;
mod rule_selector_config;

pub use adapters::primary::select::gateway::decision_view::DecisionView;
pub use adapters::primary::select::gateway::language_set_spec::LanguageSetSpec;
pub use adapters::primary::select::gateway::line_limit_spec::LineLimitSpec;
pub use adapters::primary::select::gateway::pair_view::PairView;
pub use adapters::primary::select::gateway::piece_spec::PieceSpec;
pub use adapters::primary::select::gateway::rule_spec::RuleSpec;
pub use adapters::primary::select::gateway::select_error::SelectError;
pub use adapters::primary::select::gateway::select_gateway::SelectGateway;
pub use adapters::primary::select::gateway::select_request::SelectRequest;
pub use rule_selector_config::RuleSelectorConfig;
