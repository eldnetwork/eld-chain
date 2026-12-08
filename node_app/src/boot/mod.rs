use crate::app_state::app_state_snapshot::AppStateSnapshot;
use crate::app_state::{latest_app_state_snapshot_path, latest_app_state_tip_path, AppStateTip};
use crate::storage::traits::CADOStorage;
use eld_common::cado::CadoBody;
use eld_common::error::EldError;
use tracing::{error, info};

/// Lifecycle of the ABCI app relative to local storage and Tendermint.
///
/// Runtime identifies a starting variant after config and DB are ready.
/// Successful paths end in [`AppMode::Running`].
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    /// No usable persisted tip — genesis / InitChain path.
    Fresh,
    /// Loaded a consistent tip + snapshot; still need TM height compare.
    Restore,
    /// Tip/snapshot load or validation failed.
    Corrupt,
    /// Local height and app_hash match Tendermint.
    Consistent,
    /// Local height behind Tendermint — expect replay.
    Behind,
    /// Local height ahead of Tendermint — unrecoverable without wipe.
    Ahead,
    /// Fresh (or other) path finished successfully; node is serving.
    Running,
}

/// Decide starting [`AppMode`] from local RocksDB only.
///
/// Loads tip and snapshot first, then compares those results. Does not build or
/// mutate [`crate::app_state::AppState`]. Does not query Tendermint —
/// [`AppMode::Consistent`], [`AppMode::Behind`], and [`AppMode::Ahead`] are
/// chosen later after a TM height/hash compare.
pub fn identify_app_mode(storage: &impl CADOStorage) -> Result<AppMode, EldError> {
    let tip = get_app_state_tip(storage);
    let snapshot = get_latest_snapshot(storage);

    // Tip load failed (storage error other than missing).
    if let Err(e) = &tip {
        error!(error = %e, "Failed to load AppStateTip from DB");
        // Mode: Corrupt — tip CADO unreadable.
        info!(mode = ?AppMode::Corrupt, "AppMode selected");
        return Ok(AppMode::Corrupt);
    }

    // Snapshot load failed (storage error other than missing).
    if let Err(e) = &snapshot {
        error!(error = %e, "Failed to load AppStateSnapshot from DB");
        // Mode: Corrupt — snapshot CADO unreadable.
        info!(mode = ?AppMode::Corrupt, "AppMode selected");
        return Ok(AppMode::Corrupt);
    }

    let tip = tip.expect("Err handled above");
    let snapshot = snapshot.expect("Err handled above");

    // Neither tip nor snapshot — empty local app data.
    if tip.is_none() && snapshot.is_none() {
        info!("No AppStateTip or AppStateSnapshot in DB");
        // Mode: Fresh — genesis / InitChain path.
        info!(mode = ?AppMode::Fresh, "AppMode selected");
        return Ok(AppMode::Fresh);
    }

    // Snapshot without tip — incomplete persistence.
    if tip.is_none() && snapshot.is_some() {
        error!("AppStateSnapshot present without AppStateTip");
        // Mode: Corrupt — orphan snapshot.
        info!(mode = ?AppMode::Corrupt, "AppMode selected");
        return Ok(AppMode::Corrupt);
    }

    // Tip without snapshot — incomplete persistence.
    if tip.is_some() && snapshot.is_none() {
        error!("AppStateTip present but AppStateSnapshot missing");
        // Mode: Corrupt — tip alone is not a consistent pair.
        info!(mode = ?AppMode::Corrupt, "AppMode selected");
        return Ok(AppMode::Corrupt);
    }

    let tip_cado = tip.expect("None handled above");
    let snapshot_cado = snapshot.expect("None handled above");

    let tip = match AppStateTip::deserialize_bin(tip_cado.data()) {
        Ok(tip) => tip,
        Err(e) => {
            error!(error = %e, "Failed to deserialize AppStateTip");
            // Mode: Corrupt — tip bytes unreadable.
            info!(mode = ?AppMode::Corrupt, "AppMode selected");
            return Ok(AppMode::Corrupt);
        }
    };
    let snapshot = match AppStateSnapshot::deserialize_bin(snapshot_cado.data()) {
        Ok(snapshot) => snapshot,
        Err(e) => {
            error!(error = %e, "Failed to deserialize AppStateSnapshot");
            // Mode: Corrupt — snapshot bytes unreadable.
            info!(mode = ?AppMode::Corrupt, "AppMode selected");
            return Ok(AppMode::Corrupt);
        }
    };

    // Height mismatch.
    if snapshot.block_height != tip.block_height {
        error!(
            tip_height = tip.block_height,
            snapshot_height = snapshot.block_height,
            "AppStateSnapshot height does not match AppStateTip"
        );
        // Mode: Corrupt — tip and snapshot disagree on height.
        info!(mode = ?AppMode::Corrupt, "AppMode selected");
        return Ok(AppMode::Corrupt);
    }

    // App hash mismatch.
    if snapshot.app_hash != tip.app_hash {
        error!(
            tip_app_hash = %hex::encode(tip.app_hash),
            snapshot_app_hash = %hex::encode(snapshot.app_hash),
            "AppStateSnapshot app_hash does not match AppStateTip"
        );
        // Mode: Corrupt — tip and snapshot disagree on app_hash.
        info!(mode = ?AppMode::Corrupt, "AppMode selected");
        return Ok(AppMode::Corrupt);
    }

    // Trie root mismatch.
    if snapshot.state_trie_root != tip.cado_root_hash {
        error!(
            tip_cado_root = %hex::encode(tip.cado_root_hash),
            snapshot_state_trie_root = %hex::encode(snapshot.state_trie_root),
            "AppStateSnapshot state_trie_root does not match AppStateTip cado_root_hash"
        );
        // Mode: Corrupt — tip and snapshot disagree on trie root.
        info!(mode = ?AppMode::Corrupt, "AppMode selected");
        return Ok(AppMode::Corrupt);
    }

    // Tip and snapshot present and agree; TM compare comes later.
    // Mode: Restore.
    info!(
        height = tip.block_height,
        app_hash = %hex::encode(tip.app_hash),
        mode = ?AppMode::Restore,
        "AppMode selected"
    );
    Ok(AppMode::Restore)
}

/// `Ok(None)` if missing, `Ok(Some(cado))` if present, `Err` on storage failures.
fn get_app_state_tip(storage: &impl CADOStorage) -> Result<Option<CadoBody>, EldError> {
    let path = latest_app_state_tip_path().clone();
    match storage.get_cado_by_path(path)? {
        None => Ok(None),
        Some(cado) => Ok(Some(cado)),
    }
}

/// `Ok(None)` if missing, `Ok(Some(cado))` if present, `Err` on storage failures.
fn get_latest_snapshot(storage: &impl CADOStorage) -> Result<Option<CadoBody>, EldError> {
    let path = latest_app_state_snapshot_path().clone();
    match storage.get_cado_by_path(path)? {
        None => Ok(None),
        Some(cado) => Ok(Some(cado)),
    }
}

pub fn handle_restore() -> Result<(), EldError> {
    error!("AppMode::Restore not implemented yet");
    std::process::exit(1);
}

pub fn handle_corrupt() -> Result<(), EldError> {
    error!("AppMode::Corrupt – wipe app data or restore from backup");
    std::process::exit(1);
}

pub fn handle_consistent() -> Result<(), EldError> {
    error!("AppMode::Consistent not implemented yet");
    std::process::exit(1);
}

pub fn handle_behind() -> Result<(), EldError> {
    error!("AppMode::Behind not implemented yet");
    std::process::exit(1);
}

pub fn handle_ahead() -> Result<(), EldError> {
    error!("AppMode::Ahead not implemented yet");
    std::process::exit(1);
}
