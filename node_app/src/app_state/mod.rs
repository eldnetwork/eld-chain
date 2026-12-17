//! App state lives in sibling `eld-abci-app` (same signatures).

pub use eld_abci_app::app_state::*;

// Submodules used as `crate::app_state::app_state_snapshot::…` etc.
pub mod app_state_snapshot {
    #[allow(unused_imports)] // path-compat re-export shell
    pub use eld_abci_app::app_state::app_state_snapshot::*;
}
pub mod committed_cado_cache {
    #[allow(unused_imports)] // path-compat re-export shell
    pub use eld_abci_app::app_state::committed_cado_cache::*;
}
pub mod frontier_snapshot {
    #[allow(unused_imports)] // path-compat re-export shell
    pub use eld_abci_app::app_state::frontier_snapshot::*;
}
pub mod latest_paths {
    #[allow(unused_imports)] // path-compat re-export shell
    pub use eld_abci_app::app_state::latest_paths::*;
}
pub mod live_pins {
    #[allow(unused_imports)] // path-compat re-export shell
    pub use eld_abci_app::app_state::live_pins::*;
}
pub mod nibbles {
    #[allow(unused_imports)] // path-compat re-export shell
    pub use eld_abci_app::app_state::nibbles::*;
}
pub mod state_trie {
    #[allow(unused_imports)] // path-compat re-export shell
    pub use eld_abci_app::app_state::state_trie::*;
}

#[cfg(test)]
mod tests;
