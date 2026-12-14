//! Tendermint time helpers for the HTTP client.

use eld_app_common::error::EldError;
use tendermint::Time;

/// Seconds since the Unix epoch.
pub type Timespec = u64;

/// Converts a Tendermint [`Time`] to seconds since the Unix epoch.
///
/// # Errors
///
/// Returns [`EldError::ValidationError`] when `time` is before the Unix epoch.
pub fn to_timespec(time: Time) -> Result<Timespec, EldError> {
    time.duration_since(Time::unix_epoch())
        .map(|duration| duration.as_secs())
        .map_err(|e| EldError::ValidationError {
            field: "time".to_string(),
            value: time.to_rfc3339(),
            details: format!("Failed to calculate duration since Unix epoch: {e}"),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_timespec_unix_epoch_is_zero() {
        assert_eq!(to_timespec(Time::unix_epoch()).unwrap(), 0);
    }
}
