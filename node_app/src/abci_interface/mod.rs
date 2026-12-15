//! ABCI-facing connection implementations (deliver, query wiring).
//!
//! Connection construction lives in `eld-abci-app` ([`build_abci_connections`]).
//! This process wraps those connections in the ABCI server and listens.

pub mod chain_tip;
pub mod consensus;
pub mod content;
pub mod info;
pub mod mempool;
pub mod snapshot;

pub use eld_abci_app::abci_interface::{build_abci_connections, AbciConnectionsContext};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::abci_interface::snapshot::SnapshotManager;
    use crate::app_state::AppState;
    use crate::capacity::capacity_manager::CapacityManager;
    use crate::config::ConsensusConfig;
    use crate::node_identity::LocalNodeIdentity;
    use crate::storage::hybrid_storage::HybridStorage;
    use crate::storage::rocksdb::RocksDBStorage;
    use eld_app_client::config::ClientConfig;
    use eld_app_common::capacity::CapacityConfig;
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, RwLock};
    use tempfile::TempDir;
    use tokio::sync::mpsc;

    #[tokio::test]
    async fn test_init_abci_server_invalid_storage() {
        let temp_dir = TempDir::new().unwrap();
        let invalid_path = std::path::PathBuf::from("/invalid/rocksdb");

        // Test that RocksDBStorage::new fails with invalid path
        let rocksdb_result = RocksDBStorage::new(&invalid_path);
        assert!(rocksdb_result.is_err());

        // build_abci_connections succeeds when the database path is valid.
        let valid_path = temp_dir.path().join("valid_rocksdb");
        let rocksdb_storage = Arc::new(RocksDBStorage::new(&valid_path).unwrap());
        let storage = Arc::new(HybridStorage::new(rocksdb_storage.clone()));

        // Create a minimal valid config manually
        let config = ConsensusConfig {
            chain_id: "test-chain".to_string(),
            app_host: "127.0.0.1".to_string(),
            app_port: "8080".to_string(),
            accounts: HashMap::new(),
            storage_limits: crate::config::StorageLimits::default(),
        };

        let cap_dir = temp_dir.path().join("capacity_abci_test");
        std::fs::create_dir_all(&cap_dir).unwrap();
        let consensus_config_arc = Arc::new(Mutex::new(config));
        let cli_config = ClientConfig {
            node_host: "127.0.0.1".to_string(),
            node_port: "26657".to_string(),
            chain_id: "test-chain".to_string(),
            faucet_host: "127.0.0.1".to_string(),
            faucet_port: "8080".to_string(),
            faucet_end_point: "/faucet/request".to_string(),
            faucet_url: None,
            app_port: "9001".to_string(),
            node_url: None,
            app_url: None,
        };
        let cli = Arc::new(eld_app_client::facade::ChainClient::new(
            cli_config,
            eld_app_common::fee::FeeConfig::default(),
        ));
        let local_identity = Arc::new(RwLock::new(LocalNodeIdentity::default()));

        use eld_app_common::address::Address;

        let test_provider =
            Address::parse_hex_str("0xcccccccccccccccccccccccccccccccccccccccc").expect("provider");
        let capacity_config = CapacityConfig {
            capacity_dir: cap_dir,
            max_capacity_gb: 10,
            provider_id: test_provider,
            auto_register: true,
            registration_retry_interval_secs: 60,
            tendermint_rpc_url: "http://127.0.0.1:26657".to_string(),
        };
        let content_cli = Arc::clone(&cli);
        let capacity_manager = Arc::new(CapacityManager::new(
            capacity_config,
            "wallet1".to_string(),
            cli,
            consensus_config_arc.clone(),
            eld_app_common::protocol_constants::ProtocolHandle::installed_local_dev(),
        ));

        // This should succeed with a valid config
        let result = build_abci_connections(AbciConnectionsContext {
            consensus_config: consensus_config_arc,
            protocol: eld_app_common::protocol_constants::ProtocolHandle::installed_local_dev(),
            storage: storage.clone(),
            content_temp_storage: storage.clone(),
            snapshot_manager: Arc::new(SnapshotManager::new(storage)),
            init_data: false,
            capacity_manager,
            cli: content_cli,
            local_identity,
            committed_state: Arc::new(Mutex::new(AppState::default())),
            current_state: Arc::new(Mutex::new(None)),
            pinboard_prune_tx: mpsc::unbounded_channel().0,
        })
        .await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn fresh_start_stages_config_accounts_without_db_persist() {
        use crate::storage::traits::CADOStorage;
        use eld_app_common::account::Account;
        use eld_app_common::address::Address;
        use eld_app_common::cado::{CadoPath, CadoPathKey, CadoType};
        use eld_app_common::coin::Coin;
        use eld_app_common::nonce::Nonce;

        let temp_dir = TempDir::new().unwrap();
        let valid_path = temp_dir.path().join("fresh_start_rocksdb");
        let rocksdb_storage = Arc::new(RocksDBStorage::new(&valid_path).unwrap());
        let storage = Arc::new(HybridStorage::new(rocksdb_storage.clone()));

        let genesis_address = Address::parse_hex_str("0x1234567890123456789012345678901234567890")
            .expect("genesis address");
        let genesis_account = Account::new(
            genesis_address,
            Coin::new(1_000).expect("balance"),
            Nonce::new(0),
        );
        let mut accounts = HashMap::new();
        accounts.insert("genesis".to_string(), genesis_account);

        let config = ConsensusConfig {
            chain_id: "test-chain".to_string(),
            app_host: "127.0.0.1".to_string(),
            app_port: "8080".to_string(),
            accounts,
            storage_limits: crate::config::StorageLimits::default(),
        };

        let cap_dir = temp_dir.path().join("capacity_fresh_start");
        std::fs::create_dir_all(&cap_dir).unwrap();
        let consensus_config_arc = Arc::new(Mutex::new(config));
        let cli_config = ClientConfig {
            node_host: "127.0.0.1".to_string(),
            node_port: "26657".to_string(),
            chain_id: "test-chain".to_string(),
            faucet_host: "127.0.0.1".to_string(),
            faucet_port: "8080".to_string(),
            faucet_end_point: "/faucet/request".to_string(),
            faucet_url: None,
            app_port: "9001".to_string(),
            node_url: None,
            app_url: None,
        };
        let cli = Arc::new(eld_app_client::facade::ChainClient::new(
            cli_config,
            eld_app_common::fee::FeeConfig::default(),
        ));
        let local_identity = Arc::new(RwLock::new(LocalNodeIdentity::default()));

        let test_provider =
            Address::parse_hex_str("0xcccccccccccccccccccccccccccccccccccccccc").expect("provider");
        let capacity_config = CapacityConfig {
            capacity_dir: cap_dir,
            max_capacity_gb: 10,
            provider_id: test_provider,
            auto_register: true,
            registration_retry_interval_secs: 60,
            tendermint_rpc_url: "http://127.0.0.1:26657".to_string(),
        };
        let content_cli = Arc::clone(&cli);
        let capacity_manager = Arc::new(CapacityManager::new(
            capacity_config,
            "wallet1".to_string(),
            cli,
            consensus_config_arc.clone(),
            eld_app_common::protocol_constants::ProtocolHandle::installed_local_dev(),
        ));

        let committed_state = Arc::new(Mutex::new(AppState::default()));
        build_abci_connections(AbciConnectionsContext {
            consensus_config: consensus_config_arc,
            protocol: eld_app_common::protocol_constants::ProtocolHandle::installed_local_dev(),
            storage: storage.clone(),
            content_temp_storage: storage.clone(),
            snapshot_manager: Arc::new(SnapshotManager::new(storage.clone())),
            init_data: false,
            capacity_manager,
            cli: content_cli,
            local_identity,
            committed_state: committed_state.clone(),
            current_state: Arc::new(Mutex::new(None)),
            pinboard_prune_tx: mpsc::unbounded_channel().0,
        })
        .await
        .expect("build_abci_connections");

        let account_path = CadoPath::new(CadoType::Account, CadoPathKey::Address(genesis_address))
            .expect("account path");
        assert!(
            storage
                .get_cado_by_path(account_path.clone())
                .expect("db read")
                .is_none(),
            "fresh_start must not persist config accounts to db"
        );

        let state = committed_state.lock().expect("committed lock");
        assert!(
            state
                .envelope
                .cado_cache
                .contains_key(account_path.as_str()),
            "fresh_start must stage config accounts in cado_cache"
        );
        assert!(
            state
                .envelope
                .committed_cado_cache
                .get(account_path.as_str().as_bytes())
                .is_none(),
            "committed_cado_cache must stay empty until first commit"
        );
        assert!(
            state.app_hash().is_empty(),
            "app_hash deferred until end_block"
        );
    }
}
