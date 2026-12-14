//! In-memory frontier snapshots.
//!
//! Each value is a zstd-compressed [`eld_tendermint_proto::types::AppStateSnapshot`].
//! This store is not written to the database.

use super::committed_cado_cache::CommittedCadoCache;
use super::AppState;
use eld_app_common::address::Address;
use eld_app_common::cado::CadoBody;
use eld_app_common::coin::Coin;
use eld_app_common::error::EldError;
use eld_app_common::namespace::NamespaceRecord;
use eld_app_common::node_id::NodeId;
use eld_app_common::public_key::PublicKey;
use eld_app_common::validator::{ActiveCapacityValidator, CapacityValidatorInfo, ValidatorInfo};
use eld_tendermint_proto::types::{
    AppActiveCapacityValidator, AppCapacityValidator, AppFailedProofCount, AppNamespace,
    AppStateRecord, AppValidator,
};
use prost::Message;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex};
use tracing::{error, info};

const ZSTD_LEVEL: i32 = 3;

/// How far behind the inserted frontier a snapshot may be before it is dropped.
const FRONTIER_SNAPSHOT_BUFFER_BLOCKS: i64 = 100;

/// Compressed frontier snapshots keyed by frontier. Memory only.
///
/// A stored frontier more than 100 blocks behind the one passed to `insert` is dropped.
#[derive(Clone)]
pub struct FrontierSnapshotStore {
    inner: Arc<Mutex<HashMap<i64, Vec<u8>>>>,
}

impl FrontierSnapshotStore {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Store `compressed` at `frontier`.
    ///
    /// Drops any stored frontier more than [`FRONTIER_SNAPSHOT_BUFFER_BLOCKS`] behind `frontier`.
    pub fn insert(&self, frontier: i64, compressed: Vec<u8>) {
        let mut snapshots = self.lock();
        snapshots.retain(|&stored, _| {
            stored.saturating_add(FRONTIER_SNAPSHOT_BUFFER_BLOCKS) >= frontier
        });
        snapshots.insert(frontier, compressed);
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn get(&self, frontier: i64) -> Option<Vec<u8>> {
        self.lock().get(&frontier).cloned()
    }

    /// Drops every stored frontier snapshot.
    pub fn clear(&self) {
        self.lock().clear();
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<i64, Vec<u8>>> {
        self.inner.lock().expect("frontier snapshot store lock")
    }
}

/// Encodes `state` as [`eld_tendermint_proto::types::AppStateSnapshot`].
pub fn encode(state: &AppState) -> Result<Vec<u8>, EldError> {
    let envelope = &state.envelope;
    let cache = envelope.committed_cado_cache.without_infrastructure();
    let mut records = Vec::with_capacity(cache.len());
    for (key, body) in cache.iter() {
        records.push(AppStateRecord {
            key,
            value: body.serialize_bin()?,
        });
    }
    records.sort_by(|left, right| left.key.cmp(&right.key));

    let message = eld_tendermint_proto::types::AppStateSnapshot {
        block_height: envelope.block_height,
        app_hash: state.app_hash().bytes()?.to_vec(),
        chain_id: state.chain_id.clone(),
        current_epoch: envelope.current_epoch,
        state_trie_root: envelope.state_trie.root_hash().to_vec(),
        frontier: envelope.frontier,
        records,
        epoch_heights: envelope.epoch_records_index.iter().copied().collect(),
        namespaces: envelope
            .namespace_registry_index
            .values()
            .map(|record| AppNamespace {
                namespace_slug: record.namespace_slug.clone(),
                owner: record.owner.as_bytes().to_vec(),
                registered_height: record.registered_height,
            })
            .collect(),
        validators: envelope.validators.iter().map(validator_to_proto).collect(),
        active_validators: envelope
            .active_validators
            .iter()
            .map(validator_to_proto)
            .collect(),
        capacity_validators: envelope
            .capacity_validators
            .iter()
            .map(capacity_validator_to_proto)
            .collect(),
        active_capacity_validator: envelope
            .active_capacity_validator
            .as_ref()
            .map(active_capacity_to_proto),
        failed_proof_counts: envelope
            .failed_proof_counts
            .iter()
            .map(|(address, count)| AppFailedProofCount {
                address: address.as_bytes().to_vec(),
                count: *count,
            })
            .collect(),
    };
    Ok(message.encode_to_vec())
}

/// zstd-compresses [`encode`] bytes.
pub fn compress(raw: &[u8]) -> Result<Vec<u8>, EldError> {
    zstd::stream::encode_all(raw, ZSTD_LEVEL).map_err(|err| EldError::StorageError {
        operation: "compress_frontier_snapshot".to_string(),
        details: err.to_string(),
    })
}

/// Decompresses zstd bytes produced by [`compress`].
pub fn decompress(compressed: &[u8]) -> Result<Vec<u8>, EldError> {
    zstd::stream::decode_all(compressed).map_err(|err| EldError::StorageError {
        operation: "decompress_frontier_snapshot".to_string(),
        details: err.to_string(),
    })
}

/// Decodes protobuf bytes produced by [`encode`].
pub fn decode(raw: &[u8]) -> Result<eld_tendermint_proto::types::AppStateSnapshot, EldError> {
    eld_tendermint_proto::types::AppStateSnapshot::decode(raw).map_err(|err| {
        EldError::ValidationError {
            field: "appstate".to_string(),
            value: format!("{} bytes", raw.len()),
            details: format!("Failed to decode AppStateSnapshot proto: {err}"),
        }
    })
}

/// Decompresses then decodes a frontier / summary `state_snapshot` payload.
pub fn decode_compressed(
    compressed: &[u8],
) -> Result<eld_tendermint_proto::types::AppStateSnapshot, EldError> {
    decode(&decompress(compressed)?)
}

/// Rebuilds [`AppState`] from a decoded frontier proto snapshot.
///
/// Verifies the rebuilt state-trie root against `message.state_trie_root`.
pub fn app_state_from_proto(
    message: &eld_tendermint_proto::types::AppStateSnapshot,
) -> Result<AppState, EldError> {
    let app_hash = bytes_to_hash32(&message.app_hash, "app_hash")?;
    let expected_trie_root = bytes_to_hash32(&message.state_trie_root, "state_trie_root")?;

    let mut cache = CommittedCadoCache::new();
    for record in &message.records {
        let body = CadoBody::deserialize_bin(&record.value)?;
        cache.insert(&record.key, body);
    }
    cache.calculate_hash();

    let mut namespace_registry_index = BTreeMap::new();
    for ns in &message.namespaces {
        let owner = address_from_bytes(&ns.owner, "namespace.owner")?;
        namespace_registry_index.insert(
            ns.namespace_slug.clone(),
            NamespaceRecord {
                namespace_slug: ns.namespace_slug.clone(),
                owner,
                registered_height: ns.registered_height,
            },
        );
    }

    let mut state = AppState::default();
    state.set_app_hash(app_hash);
    state.chain_id = message.chain_id.clone();
    state.envelope.block_height = message.block_height;
    state.envelope.current_epoch = message.current_epoch;
    state.envelope.frontier = message.frontier;
    state.envelope.committed_cado_cache = cache;
    state.envelope.epoch_records_index = message
        .epoch_heights
        .iter()
        .copied()
        .collect::<BTreeSet<_>>();
    state.envelope.namespace_registry_index = namespace_registry_index;
    state.envelope.validators = message
        .validators
        .iter()
        .map(validator_from_proto)
        .collect::<Result<Vec<_>, _>>()?;
    state.envelope.active_validators = message
        .active_validators
        .iter()
        .map(validator_from_proto)
        .collect::<Result<Vec<_>, _>>()?;
    state.envelope.capacity_validators = message
        .capacity_validators
        .iter()
        .map(capacity_validator_from_proto)
        .collect::<Result<Vec<_>, _>>()?;
    state.envelope.active_capacity_validator = message
        .active_capacity_validator
        .as_ref()
        .map(active_capacity_from_proto)
        .transpose()?;
    let mut failed_proof_counts = BTreeMap::new();
    for entry in &message.failed_proof_counts {
        let address = address_from_bytes(&entry.address, "failed_proof_counts.address")?;
        failed_proof_counts.insert(address, entry.count);
    }
    state.envelope.failed_proof_counts = failed_proof_counts;

    state.envelope.rebuild_state_trie_from_cache();
    let rebuilt_root = state.envelope.state_trie.root_hash();
    if rebuilt_root != expected_trie_root {
        return Err(EldError::ValidationError {
            field: "state_trie_root".to_string(),
            value: hex::encode(rebuilt_root),
            details: format!(
                "Rebuilt state trie root (0x{}) does not match snapshot (0x{})",
                hex::encode(rebuilt_root),
                hex::encode(expected_trie_root)
            ),
        });
    }

    Ok(state)
}

/// Decompresses summary `appstate` bytes and rebuilds [`AppState`].
pub fn app_state_from_compressed(compressed: &[u8]) -> Result<AppState, EldError> {
    app_state_from_proto(&decode_compressed(compressed)?)
}

/// Encodes `state`, compresses it, and inserts the bytes at its frontier.
pub fn store_frontier_snapshot(store: &FrontierSnapshotStore, state: &AppState) {
    let frontier = state.envelope.frontier;
    let raw = match encode(state) {
        Ok(bytes) => bytes,
        Err(err) => {
            error!(
                frontier,
                error = %err,
                "frontier snapshot encode failed"
            );
            return;
        }
    };
    match compress(&raw) {
        Ok(compressed) => {
            info!(
                frontier,
                bytes = compressed.len(),
                "stored frontier snapshot in memory"
            );
            store.insert(frontier, compressed);
        }
        Err(err) => {
            error!(
                frontier,
                error = %err,
                "frontier snapshot compression failed"
            );
        }
    }
}

fn validator_to_proto(validator: &ValidatorInfo) -> AppValidator {
    AppValidator {
        address: validator.address.as_bytes().to_vec(),
        stake: validator.stake.amount().to_string(),
        public_key: validator.public_key.clone(),
    }
}

fn capacity_validator_to_proto(validator: &CapacityValidatorInfo) -> AppCapacityValidator {
    AppCapacityValidator {
        address: validator.address.as_bytes().to_vec(),
        stake: validator.stake.amount().to_string(),
        public_key: validator.public_key.as_bytes().to_vec(),
        storage_capacity: validator.storage_capacity,
        merkle_root: validator.merkle_root.map(|bytes| bytes.to_vec()),
        seed: validator.seed.map(|bytes| bytes.to_vec()),
        chunk_count: validator.chunk_count,
        registered_at: validator.registered_at,
        last_merkle_root_update: validator.last_merkle_root_update,
        registered_block: validator.registered_block,
        registration_duration: validator.registration_duration,
        node_id: validator.node_id.as_bytes().to_vec(),
    }
}

fn active_capacity_to_proto(validator: &ActiveCapacityValidator) -> AppActiveCapacityValidator {
    AppActiveCapacityValidator {
        validator_address: validator.validator_address.as_bytes().to_vec(),
        epoch: validator.epoch,
        challenged_providers: validator
            .challenged_providers
            .iter()
            .map(|address| address.as_bytes().to_vec())
            .collect(),
        subscribed_topics: validator.subscribed_topics.clone(),
    }
}

fn bytes_to_hash32(bytes: &[u8], field: &str) -> Result<[u8; 32], EldError> {
    <[u8; 32]>::try_from(bytes).map_err(|_| EldError::ValidationError {
        field: field.to_string(),
        value: format!("{} bytes", bytes.len()),
        details: format!("{field} must be 32 bytes"),
    })
}

fn address_from_bytes(bytes: &[u8], field: &str) -> Result<Address, EldError> {
    let arr = <[u8; 20]>::try_from(bytes).map_err(|_| EldError::ValidationError {
        field: field.to_string(),
        value: format!("{} bytes", bytes.len()),
        details: format!("{field} must be 20 bytes"),
    })?;
    Ok(Address::from_bytes(arr))
}

fn coin_from_amount_string(stake: &str, field: &str) -> Result<Coin, EldError> {
    let amount: u128 = stake.parse().map_err(|err| EldError::ValidationError {
        field: field.to_string(),
        value: stake.to_string(),
        details: format!("invalid stake amount: {err}"),
    })?;
    Coin::new(amount).map_err(|err| EldError::ValidationError {
        field: field.to_string(),
        value: stake.to_string(),
        details: err.to_string(),
    })
}

fn validator_from_proto(validator: &AppValidator) -> Result<ValidatorInfo, EldError> {
    Ok(ValidatorInfo {
        address: address_from_bytes(&validator.address, "validator.address")?,
        stake: coin_from_amount_string(&validator.stake, "validator.stake")?,
        public_key: validator.public_key.clone(),
    })
}

fn optional_hash32(bytes: &Option<Vec<u8>>, field: &str) -> Result<Option<[u8; 32]>, EldError> {
    match bytes {
        None => Ok(None),
        Some(value) if value.is_empty() => Ok(None),
        Some(value) => Ok(Some(bytes_to_hash32(value, field)?)),
    }
}

fn capacity_validator_from_proto(
    validator: &AppCapacityValidator,
) -> Result<CapacityValidatorInfo, EldError> {
    let public_key_bytes = bytes_to_hash32(&validator.public_key, "capacity_validator.public_key")?;
    Ok(CapacityValidatorInfo {
        address: address_from_bytes(&validator.address, "capacity_validator.address")?,
        stake: coin_from_amount_string(&validator.stake, "capacity_validator.stake")?,
        public_key: PublicKey::new(public_key_bytes)?,
        storage_capacity: validator.storage_capacity,
        merkle_root: optional_hash32(&validator.merkle_root, "capacity_validator.merkle_root")?,
        seed: optional_hash32(&validator.seed, "capacity_validator.seed")?,
        chunk_count: validator.chunk_count,
        registered_at: validator.registered_at,
        last_merkle_root_update: validator.last_merkle_root_update,
        registered_block: validator.registered_block,
        registration_duration: validator.registration_duration,
        node_id: NodeId::from_slice(&validator.node_id)?,
    })
}

fn active_capacity_from_proto(
    validator: &AppActiveCapacityValidator,
) -> Result<ActiveCapacityValidator, EldError> {
    Ok(ActiveCapacityValidator {
        validator_address: address_from_bytes(
            &validator.validator_address,
            "active_capacity.validator_address",
        )?,
        epoch: validator.epoch,
        challenged_providers: validator
            .challenged_providers
            .iter()
            .map(|bytes| address_from_bytes(bytes, "active_capacity.challenged_providers"))
            .collect::<Result<Vec<_>, _>>()?,
        subscribed_topics: validator.subscribed_topics.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::SigningKey;
    use eld_app_common::cado::{CADOMetadata, CadoBody, CadoPath, CadoType};
    use eld_app_common::constants::cado::PATH_PREFIX_ACCOUNT;

    /// App state shaped like production at a frontier: CADOs, validators, and
    /// every envelope field that `calculate_app_hash` includes.
    fn hashed_frontier_app_state() -> AppState {
        let mut state = AppState::default();
        state.chain_id = "eld-testnet-tempelhof".to_string();
        state.envelope.init_empty_trie();
        state.envelope.block_height = 40;
        state.envelope.current_epoch = 2;
        state.envelope.frontier = 40;

        let account_path = CadoPath::parse(&format!(
            "{}{}",
            PATH_PREFIX_ACCOUNT, "0x1234567890123456789012345678901234567890"
        ))
        .expect("account path");
        let account_cado = CadoBody::mutable_new(
            vec![1, 2, 3, 4],
            CADOMetadata::new(
                CadoType::Account,
                "0x1234567890123456789012345678901234567890",
            ),
        );
        let account_hash = account_cado.content_hash();
        state
            .envelope
            .committed_cado_cache
            .insert(account_path.as_str().as_bytes(), account_cado);
        state
            .envelope
            .state_trie
            .insert(account_path.as_str().as_bytes(), &account_hash);

        let validator = ValidatorInfo {
            address: Address::parse_hex_str("0xaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
                .expect("address"),
            stake: Coin::new(1_000).expect("stake"),
            public_key: vec![0x11; 32],
        };
        state.envelope.validators = vec![validator.clone()];
        state.envelope.active_validators = vec![validator];

        let capacity_provider = CapacityValidatorInfo {
            address: Address::parse_hex_str("0xbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")
                .expect("address"),
            stake: Coin::new(500).expect("capacity stake"),
            public_key: PublicKey::from(SigningKey::from_bytes(&[0x44; 32]).verifying_key()),
            storage_capacity: 1_024 * 1_024,
            merkle_root: Some([0x22; 32]),
            seed: Some([0x33; 32]),
            chunk_count: Some(16),
            registered_at: Some(39),
            last_merkle_root_update: Some(40),
            registered_block: 30,
            registration_duration: 100,
            node_id: NodeId::from_slice(&[0x11; 20]).expect("node id"),
        };
        state.envelope.capacity_validators = vec![capacity_provider];
        state.envelope.active_capacity_validator = Some(ActiveCapacityValidator {
            validator_address: Address::parse_hex_str("0xcccccccccccccccccccccccccccccccccccccccc")
                .expect("address"),
            epoch: 2,
            challenged_providers: vec![Address::parse_hex_str(
                "0xbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            )
            .expect("address")],
            subscribed_topics: vec!["capacity.proof".to_string()],
        });
        state.envelope.failed_proof_counts.insert(
            Address::parse_hex_str("0xbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").expect("address"),
            3,
        );

        // Same as EndBlock: hash the envelope, then store it.
        let app_hash = state.envelope.calculate_app_hash();
        state.set_app_hash(app_hash);
        state
    }

    /// Summary body is zstd(AppStateSnapshot). After restore, recalculating the
    /// envelope hash must match the original — not only the embedded app_hash field.
    #[test]
    fn summary_body_round_trip_preserves_calculate_app_hash() {
        let original = hashed_frontier_app_state();
        let original_hash = original.envelope.calculate_app_hash();
        assert_eq!(
            original.app_hash().bytes().expect("stored"),
            original_hash,
            "fixture must store the same hash EndBlock would"
        );

        let compressed = compress(&encode(&original).expect("encode")).expect("compress");
        let restored = app_state_from_compressed(&compressed).expect("restore");

        assert_eq!(
            restored.app_hash().bytes().expect("stored restored"),
            original_hash,
            "embedded app_hash field must match summary header"
        );
        assert_eq!(
            restored.envelope.block_height,
            original.envelope.block_height
        );
        assert_eq!(
            restored.envelope.current_epoch,
            original.envelope.current_epoch
        );
        assert_eq!(restored.envelope.frontier, original.envelope.frontier);
        assert_eq!(
            restored.envelope.state_trie.root_hash(),
            original.envelope.state_trie.root_hash()
        );
        assert_eq!(
            restored.envelope.validators.len(),
            original.envelope.validators.len()
        );
        assert_eq!(
            restored.envelope.active_validators.len(),
            original.envelope.active_validators.len()
        );
        assert_eq!(
            restored
                .envelope
                .capacity_validators
                .iter()
                .map(|v| v.node_id)
                .collect::<Vec<_>>(),
            original
                .envelope
                .capacity_validators
                .iter()
                .map(|v| v.node_id)
                .collect::<Vec<_>>(),
            "capacity_validators.node_id must round-trip"
        );
        assert_eq!(
            restored.envelope.failed_proof_counts, original.envelope.failed_proof_counts,
            "failed_proof_counts must round-trip"
        );
        assert_eq!(
            restored.envelope.calculate_app_hash(),
            original_hash,
            "recomputed hash over restored envelope data must match original"
        );
    }

    #[test]
    fn insert_and_get_round_trip() {
        let store = FrontierSnapshotStore::new();
        assert!(store.get(4).is_none());
        store.insert(4, vec![1, 2, 3]);
        assert_eq!(store.get(4), Some(vec![1, 2, 3]));
    }

    #[test]
    fn frontier_within_buffer_keeps_the_previous_snapshot() {
        let store = FrontierSnapshotStore::new();
        store.insert(4, vec![1]);
        store.insert(104, vec![2]);
        assert_eq!(store.get(4), Some(vec![1]));
        assert_eq!(store.get(104), Some(vec![2]));
    }

    #[test]
    fn frontier_more_than_buffer_behind_is_dropped() {
        let store = FrontierSnapshotStore::new();
        store.insert(4, vec![1]);
        store.insert(105, vec![2]);
        assert!(store.get(4).is_none());
        assert_eq!(store.get(105), Some(vec![2]));
    }

    #[test]
    fn older_frontier_keeps_the_newer_snapshot() {
        let store = FrontierSnapshotStore::new();
        store.insert(200, vec![1]);
        store.insert(50, vec![2]);
        assert_eq!(store.get(200), Some(vec![1]));
        assert_eq!(store.get(50), Some(vec![2]));
    }

    #[test]
    fn encode_is_the_tendermint_proto() {
        use prost::Message;

        let mut state = super::super::AppState::default();
        state.set_app_hash([0x11; 32]);
        state.chain_id = "eld-dev".to_string();
        state.envelope.init_empty_trie();
        state.envelope.block_height = 20;
        state.envelope.frontier = 17;
        let raw = super::encode(&state).expect("encode");
        let message =
            eld_tendermint_proto::types::AppStateSnapshot::decode(raw.as_slice()).expect("proto");
        assert_eq!(message.frontier, 17);
        assert_eq!(message.block_height, 20);
        assert_eq!(message.chain_id, "eld-dev");
        assert_eq!(message.app_hash, [0x11; 32]);
        let compressed = super::compress(&raw).expect("compress");
        let decoded = zstd::stream::decode_all(compressed.as_slice()).expect("decompress");
        assert_eq!(decoded, raw);
    }

    #[test]
    fn encode_compress_decode_round_trip_restores_app_state() {
        let mut state = super::super::AppState::default();
        state.set_app_hash([0x22; 32]);
        state.chain_id = "eld-dev".to_string();
        state.envelope.init_empty_trie();
        state.envelope.block_height = 42;
        state.envelope.current_epoch = 3;
        state.envelope.frontier = 40;
        state.envelope.epoch_records_index = [1, 2, 3].into_iter().collect();

        let compressed = compress(&encode(&state).expect("encode")).expect("compress");
        let restored = app_state_from_compressed(&compressed).expect("restore");

        assert_eq!(restored.app_hash().bytes().expect("hash"), [0x22; 32]);
        assert_eq!(restored.chain_id, "eld-dev");
        assert_eq!(restored.envelope.block_height, 42);
        assert_eq!(restored.envelope.current_epoch, 3);
        assert_eq!(restored.envelope.frontier, 40);
        assert_eq!(
            restored.envelope.epoch_records_index,
            state.envelope.epoch_records_index
        );
        assert_eq!(
            restored.envelope.state_trie.root_hash(),
            state.envelope.state_trie.root_hash()
        );
    }

    #[test]
    fn clear_drops_all_frontiers() {
        let store = FrontierSnapshotStore::new();
        store.insert(1, vec![1]);
        store.insert(2, vec![2]);
        store.clear();
        assert!(store.get(1).is_none());
        assert!(store.get(2).is_none());
    }

    #[test]
    fn same_frontier_overwrites() {
        let store = FrontierSnapshotStore::new();
        store.insert(10, vec![1]);
        store.insert(10, vec![2]);
        assert_eq!(store.get(10), Some(vec![2]));
    }
}
