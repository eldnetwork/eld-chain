//! On-chain namespace registry: slug rules and [`NamespaceRecord`] CADO payload.

use crate::address::Address;
use crate::cado::{CadoPath, CadoPathKey, CadoType, DeserializableBin};
use crate::error::EldError;
use bincode;
use serde::{Deserialize, Serialize};

pub use eld_app_common::namespace::{
    is_reserved_namespace_slug, normalize_content_upload_namespace, normalize_namespace_slug,
    resolve_optional_namespace, validate_content_upload_namespace_slug, validate_namespace_slug,
};

/// Immutable CADO payload at `/@eld/namespace/{namespace_slug}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamespaceRecord {
    /// Canonical slug (matches the path name segment).
    pub namespace_slug: String,
    /// Registrant address at registration time.
    pub owner: Address,
    /// Block height when the namespace was registered (`block_height + 1` at deliver).
    pub registered_height: u64,
}

impl NamespaceRecord {
    /// Serializes this record for immutable CADO storage.
    pub fn serialize_bin(&self) -> Result<Vec<u8>, EldError> {
        bincode::serialize(self).map_err(|e| EldError::StorageError {
            operation: "serialize_namespace_record".to_string(),
            details: format!("Failed to serialize NamespaceRecord: {e}"),
        })
    }

    /// Deserializes from CADO payload bytes.
    pub fn deserialize_bin(data: &[u8]) -> Result<Self, EldError> {
        bincode::deserialize(data).map_err(|e| EldError::StorageError {
            operation: "deserialize_namespace_record".to_string(),
            details: format!("Failed to deserialize NamespaceRecord: {e}"),
        })
    }
}

impl DeserializableBin for NamespaceRecord {
    fn deserialize_bin(data: &[u8]) -> Result<Self, EldError> {
        NamespaceRecord::deserialize_bin(data)
    }
}

/// When namespace is set, ensures it is registered and owned by `signer`.
pub fn validate_namespace_upload_authorization<F>(
    namespace: Option<String>,
    signer: Address,
    lookup: F,
) -> Result<Option<String>, EldError>
where
    F: FnOnce(String) -> Result<Option<NamespaceRecord>, EldError>,
{
    let Some(canonical) = resolve_optional_namespace(namespace)? else {
        return Ok(None);
    };

    let record = lookup(canonical.clone())?.ok_or_else(|| EldError::ValidationError {
        field: "namespace".to_string(),
        value: canonical.clone(),
        details: "Namespace is not registered".to_string(),
    })?;

    if record.owner != signer {
        return Err(EldError::ValidationError {
            field: "namespace".to_string(),
            value: canonical,
            details: "Signer is not the namespace owner".to_string(),
        });
    }

    Ok(Some(canonical))
}

/// Maps a slug to the on-chain namespace registration [`CadoPath`] (`/@eld/namespace/{slug}`).
///
/// Normalizes and validates the slug, rejects reserved names. Does not check registration.
pub fn slug_to_namespace_cadopath(slug: &str) -> Result<CadoPath, EldError> {
    let canonical = normalize_namespace_slug(slug)?;
    if is_reserved_namespace_slug(&canonical) {
        return Err(EldError::ValidationError {
            field: "namespace_slug".to_string(),
            value: canonical,
            details: "Namespace slug is reserved".to_string(),
        });
    }
    CadoPath::new(CadoType::Namespace, CadoPathKey::NamespaceSlug(&canonical))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::cado::PATH_PREFIX_NAMESPACE_REGISTRY;

    #[test]
    fn slug_to_namespace_cadopath_builds_expected_path() {
        let path = slug_to_namespace_cadopath("peter").expect("path");
        assert_eq!(path.as_str(), "/@eld/namespace/peter");
        assert_eq!(
            path.as_str(),
            format!("{PATH_PREFIX_NAMESPACE_REGISTRY}peter")
        );
    }

    #[test]
    fn slug_to_namespace_cadopath_rejects_reserved() {
        assert!(slug_to_namespace_cadopath("eld").is_err());
        assert!(slug_to_namespace_cadopath("pinboard").is_err());
    }

    #[test]
    fn validate_namespace_upload_authorization_owner_and_registry() {
        let owner =
            Address::parse_hex_str("0xe17404c417fa10cc04fdf73604fcacca8d0a687c").expect("address");
        let other =
            Address::parse_hex_str("0x23b1f0b6199479b5d04fb54e21df14d51530b7b1").expect("address");
        let record = NamespaceRecord {
            namespace_slug: "peterpan".to_string(),
            owner,
            registered_height: 1,
        };

        let lookup_ok = |_| Ok(Some(record.clone()));
        assert_eq!(
            validate_namespace_upload_authorization(Some("peterpan".to_string()), owner, lookup_ok)
                .unwrap(),
            Some("peterpan".to_string())
        );

        let lookup_missing = |_| Ok(None);
        assert!(validate_namespace_upload_authorization(
            Some("peterpan".to_string()),
            owner,
            lookup_missing
        )
        .is_err());

        let lookup_ok2 = |_| Ok(Some(record.clone()));
        assert!(validate_namespace_upload_authorization(
            Some("peterpan".to_string()),
            other,
            lookup_ok2
        )
        .is_err());

        assert_eq!(
            validate_namespace_upload_authorization(None, owner, |_| {
                panic!("lookup must not run")
            })
            .unwrap(),
            None
        );
    }

    #[test]
    fn namespace_record_bincode_roundtrip() {
        let owner =
            Address::parse_hex_str("0xe17404c417fa10cc04fdf73604fcacca8d0a687c").expect("address");
        let record = NamespaceRecord {
            namespace_slug: "peter".to_string(),
            owner,
            registered_height: 42,
        };
        let bytes = record.serialize_bin().expect("serialize");
        let decoded = NamespaceRecord::deserialize_bin(&bytes).expect("deserialize");
        assert_eq!(record, decoded);
    }
}
