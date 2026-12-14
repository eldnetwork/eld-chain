//! CWD JSON config: [`client_config`] types and file loading helpers.
//!
//! Implementation lives in sibling [`eld_app_client`].

pub use eld_app_client::config::client_config;
pub use eld_app_client::config::{
    get_client_setup, get_client_setup_from_arg, get_config, get_config_from_arg,
    load_client_setup, ClientConfig, ClientSetup, ConsensusConfig, FeeConfig,
    BROADCAST_TX_COMMIT_WITH_BODY_URL_PATH, CONSENSUS_CONFIG_PATH, DEFAULT_CONFIG_PATH, HEX_PREFIX,
    WALLETS_PATH,
};
