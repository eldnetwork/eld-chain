use crate::storage::traits::CADOStorage;
use eld_common::error::EldError;
use tracing::error;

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

/// Decide starting mode from local storage only (after config and DB are ready).
///
/// Step 1: always [`AppMode::Fresh`]. Later steps inspect tip/snapshot.
pub fn identify_app_mode(_storage: &impl CADOStorage) -> Result<AppMode, EldError> {
    Ok(AppMode::Fresh)
}

pub fn handle_restore() -> Result<(), EldError> {
    error!("AppMode::Restore not implemented yet");
    std::process::exit(1);
}

pub fn handle_corrupt() -> Result<(), EldError> {
    error!("AppMode::Corrupt not implemented yet");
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
