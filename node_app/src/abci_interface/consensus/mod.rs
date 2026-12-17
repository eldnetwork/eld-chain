//! ABCI `Consensus` connection lives in sibling `eld-abci-app` (same signatures).

pub mod tx_deliver {
    #[allow(unused_imports)] // path-compat re-export shell
    pub use eld_abci_app::abci_interface::consensus::tx_deliver::*;
}
pub mod tx_processor {
    #[allow(unused_imports)] // path-compat re-export shell
    pub use eld_abci_app::abci_interface::consensus::tx_processor::*;
}

#[allow(unused_imports)] // path-compat re-export shell
pub use eld_abci_app::abci_interface::consensus::{
    ConsensusConnection, ConsensusConnectionNewContext,
};

#[cfg(test)]
#[allow(unused_imports)]
pub(crate) use eld_abci_app::abci_interface::consensus::{
    second_to_last_epoch_height, ValidatorRewardManager,
};

#[cfg(test)]
mod tests;
