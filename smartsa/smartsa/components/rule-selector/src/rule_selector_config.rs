use crate::adapters::primary::select::gateway::select_error::SelectError;
use crate::adapters::primary::select::gateway::select_gateway::SelectGateway;
use crate::adapters::primary::select::gateway::select_request::SelectRequest;

/// Wires the rule selector's gateway.
pub struct RuleSelectorConfig;

impl RuleSelectorConfig {
    /// The gateway with every pattern of `request` compiled once.
    ///
    /// # Errors
    ///
    /// The first pattern that does not compile, with its rule and key.
    pub fn gateway(request: &SelectRequest) -> Result<SelectGateway, SelectError> {
        SelectGateway::new(request)
    }
}
