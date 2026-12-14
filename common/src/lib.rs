#![doc = include_str!("../README.md")]
#![warn(missing_docs, unreachable_pub)]

// `missing_docs` is enforced on Address, Tx, Wallet, the typed IDs, and EldError.
// Other modules still have a large undocumented public surface.
/// Account balance/nonce (owned by `eld-app-common`).
pub use eld_app_common::account;
/// Account address (owned by `eld-app-common`).
pub use eld_app_common::address;
/// CADO paths and envelopes (owned by `eld-app-common`).
pub use eld_app_common::cado;
/// Capacity proof helpers (owned by `eld-app-common`).
pub use eld_app_common::capacity;
/// Capacity challenge helpers (owned by `eld-app-common`).
pub use eld_app_common::capacity_challenge;
/// Capacity merkle root (owned by `eld-app-common`).
pub use eld_app_common::capacity_merkle_root;
/// Capacity proof wire types (owned by `eld-app-common`).
pub use eld_app_common::capacity_proof;
/// Capacity seed (owned by `eld-app-common`).
pub use eld_app_common::capacity_seed;
/// Challenge id (owned by `eld-app-common`).
pub use eld_app_common::challenge_id;
/// Coin amount (owned by `eld-app-common`).
pub use eld_app_common::coin;
/// Compile-time constants (owned by `eld-app-common`).
pub use eld_app_common::constants;
/// Content id (owned by `eld-app-common`).
pub use eld_app_common::content_id;
/// Shared error type (owned by `eld-app-common`).
pub use eld_app_common::error;
#[allow(missing_docs)]
pub mod fee;
/// Log sanitizers (owned by `eld-app-common`).
pub use eld_app_common::logging;
/// Manifest id (owned by `eld-app-common`).
pub use eld_app_common::manifest_id;
#[allow(missing_docs)]
pub mod missing_content;
pub mod namespace;
/// Tendermint peer / node id (owned by `eld-app-common`).
pub use eld_app_common::node_id;
/// Account nonce (owned by `eld-app-common`).
pub use eld_app_common::nonce;
#[allow(missing_docs)]
pub mod pinboard;
#[allow(missing_docs)]
pub mod protocol_constants;
/// Ed25519 verifying key for capacity-validator registry (owned by `eld-app-common`).
pub use eld_app_common::public_key;
/// Staking account (owned by `eld-app-common`).
pub use eld_app_common::staking_account;
#[allow(missing_docs)]
pub mod storage;
/// Transaction wire types (owned by `eld-app-common`).
pub use eld_app_common::tx;
/// JSON helpers (owned by `eld-app-common`).
pub use eld_app_common::utils;
pub mod validation;
/// Validator / epoch registry types (owned by `eld-app-common`).
pub use eld_app_common::validator;
pub mod wallet;

pub use eld_app_common::{
    Address, CapacityMerkleRoot, CapacitySeed, ChallengeId, ContentId, ManifestId, NodeId,
    PublicKey,
};
use tendermint::Time; // Re-export Address

/// Seconds since UNIX epoch
pub type Timespec = u64;

/// Converts a Tendermint [`Time`] to seconds since the Unix epoch.
///
/// # Errors
///
/// Returns [`error::EldError::ValidationError`] when `time` is before the Unix epoch.
///
/// # Examples
///
/// ```
/// use eld_common::to_timespec;
/// use tendermint::Time;
///
/// assert_eq!(to_timespec(Time::unix_epoch()).unwrap(), 0);
/// ```
pub fn to_timespec(time: Time) -> Result<Timespec, error::EldError> {
    time.duration_since(Time::unix_epoch())
        .map(|duration| duration.as_secs())
        .map_err(|e| error::EldError::ValidationError {
            field: "time".to_string(),
            value: time.to_rfc3339(),
            details: format!("Failed to calculate duration since Unix epoch: {e}"),
        })
}

/// Builds an indexed ABCI (`abci-rs`) event attribute from UTF-8 key and value strings.
///
/// Wire construction lives in [`tx::create_event_attribute`]; this converts into the
/// ABCI socket type used by `eld-node`.
pub fn create_event_attribute(key: String, value: String) -> abci::types::EventAttribute {
    let attr = tx::create_event_attribute(key, value);
    abci::types::EventAttribute {
        key: attr.key,
        value: attr.value,
        index: attr.index,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_timespec_unix_epoch_is_zero() {
        assert_eq!(to_timespec(Time::unix_epoch()).unwrap(), 0);
    }
}
