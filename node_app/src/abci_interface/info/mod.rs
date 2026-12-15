//! Re-export ABCI Info connection and query processors from sibling `eld-abci-app` (same signatures).

#[allow(unused_imports)] // path-compat re-export shell
pub use eld_abci_app::abci_interface::info::*;
