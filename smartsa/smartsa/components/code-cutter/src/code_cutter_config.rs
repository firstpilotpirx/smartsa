use crate::adapters::primary::cut::gateway::cut_gateway::CutGateway;
use crate::adapters::secondary::parser::tree_sitter::tree_sitter_parser::TreeSitterParser;
use crate::core::application::cut_pieces::CutPieces;

/// Wires the tree-sitter parser into the use case and its gateway.
pub struct CodeCutterConfig;

impl CodeCutterConfig {
    /// The gateway that parses code with tree-sitter.
    #[must_use]
    pub fn gateway() -> CutGateway {
        CutGateway::new(CutPieces::new(Box::new(TreeSitterParser::new())))
    }
}
