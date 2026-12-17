//! Deletes pinboard metadata and indexes for pins EndBlock has dropped.
//!
//! The worker lives in `eld-abci-app`. This module keeps the `eld-node` path.

pub use eld_abci_app::storage::pinboard_prune::start_pinboard_prune_worker;
