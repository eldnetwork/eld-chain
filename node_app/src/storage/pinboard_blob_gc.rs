//! Deletes capacity-slot bytes for pinboard content whose posts have all expired.
//!
//! The worker lives in `eld-abci-app`. This module keeps the `eld-node` path.

pub use eld_abci_app::storage::pinboard_blob_gc::start_pinboard_blob_gc_worker;
