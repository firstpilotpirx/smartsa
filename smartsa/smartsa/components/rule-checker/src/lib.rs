//! Rule checker: asks the LLM one yes/no question per piece + rule pair and
//! keeps only the answers that hold up.
//!
//! Other components use only the gateway types re-exported here. The modules
//! are public for this crate's own integration tests.

#[doc(hidden)]
pub mod adapters;
#[doc(hidden)]
pub mod core;
