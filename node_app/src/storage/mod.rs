//! Storage lives in sibling `eld-abci-app` (same signatures).
//! Pinboard prune and blob GC workers live there too. These modules re-export
//! the start functions so `runtime` keeps its call.

pub mod pinboard_blob_gc;
pub mod pinboard_prune;

pub mod cado_key_generator {
    #[allow(unused_imports)] // path-compat re-export shell
    pub use eld_abci_app::storage::cado_key_generator::*;
}
pub mod hybrid_storage {
    pub use eld_abci_app::storage::hybrid_storage::*;
}
pub mod rate_limiter {
    #[allow(unused_imports)] // path-compat re-export shell
    pub use eld_abci_app::storage::rate_limiter::*;
}
pub mod rocksdb {
    pub use eld_abci_app::storage::rocksdb::*;
}
pub mod traits {
    pub use eld_abci_app::storage::traits::*;
}
