use super::connection::ConsensusConnection;
use crate::errors::handle_fatal_eld_error;
use crate::storage::traits::ConsensusConnectionStorage;
use abci::types::*;
use eld_app_common::address::Address;
use eld_app_common::error::EldError;
use eld_app_common::validator::CapacityValidatorInfo;
use tracing::{info, warn};

/// Start height of the second-to-last epoch at `tip`.
///
/// Epoch `E` is `tip / blocks_per_epoch`. Returns `(E - 1) * blocks_per_epoch` when
/// `E >= 1`, else 0. Matches eld-tendermint summary live-range math so previous and
/// current epochs stay above the prune/summary floor.
#[must_use]
pub(crate) fn second_to_last_epoch_height(tip: i64, blocks_per_epoch: i64) -> i64 {
    if tip < 0 || blocks_per_epoch <= 0 {
        return 0;
    }
    let epoch = tip / blocks_per_epoch;
    if epoch < 1 {
        return 0;
    }
    (epoch - 1) * blocks_per_epoch
}

/// True when `current_block` is past `registered_block + registration_duration`.
fn capacity_registration_expired(provider: &CapacityValidatorInfo, current_block: u64) -> bool {
    current_block
        > provider
            .registered_block
            .saturating_add(provider.registration_duration)
}

/// Drops capacity validators whose registration lease has ended. Returns how many were removed.
fn expire_capacity_registrations(
    capacity_validators: &mut Vec<CapacityValidatorInfo>,
    current_block: u64,
) -> usize {
    let before_count = capacity_validators.len();
    capacity_validators.retain(|provider| {
        let expired = capacity_registration_expired(provider, current_block);
        if expired {
            info!(
                address = %provider.address,
                registered_block = provider.registered_block,
                registration_duration = provider.registration_duration,
                current_block,
                "Capacity registration expired, removing from capacity_validators"
            );
        }
        !expired
    });
    before_count - capacity_validators.len()
}

impl<S> ConsensusConnection<S>
where
    S: ConsensusConnectionStorage,
{
    pub(crate) async fn end_block_inner(
        &self,
        end_block_request: RequestEndBlock,
    ) -> ResponseEndBlock {
        // calculate new epoch
        let new_block_height = end_block_request.height;
        let new_epoch = new_block_height / self.protocol_constants().blocks_per_epoch;
        let validator_updates;
        let mut epoch_challenge_plan: Option<(Address, Vec<Address>, i64)> = None;
        let current_epoch: i64;
        let mut updated_frontier = 0i64;

        // Scope for mutex lock
        {
            let mut current_state_lock = match self.current_state.lock() {
                Ok(lock) => lock,
                Err(e) => {
                    handle_fatal_eld_error(e.into());
                }
            };

            let current_state = match current_state_lock.as_mut() {
                Some(state) => state,
                None => {
                    handle_fatal_eld_error(EldError::InitializationError {
                        component: "current state".to_string(),
                        details: "state is None in end_block".to_string(),
                    });
                }
            };

            current_epoch = current_state.envelope.current_epoch;

            current_state.envelope.block_height = new_block_height;

            if new_epoch > current_epoch {
                info!(new_epoch = new_epoch, "Starting new epoch");

                let removed = expire_capacity_registrations(
                    &mut current_state.envelope.capacity_validators,
                    new_block_height as u64,
                );
                if removed > 0 {
                    info!(
                        removed,
                        remaining = current_state.envelope.capacity_validators.len(),
                        "Removed expired capacity registrations from capacity_validators"
                    );
                }

                // Calculate and log total reserved capacity across all capacity providers
                let total_reserved_capacity: u64 = current_state
                    .envelope
                    .capacity_validators
                    .iter()
                    .map(|p| p.storage_capacity)
                    .sum();

                // Convert to GB for readability
                let total_capacity_gb = total_reserved_capacity as f64 / (1024.0 * 1024.0 * 1024.0);
                let provider_count = current_state.envelope.capacity_validators.len();

                info!(
                    epoch = new_epoch,
                    total_reserved_capacity_bytes = total_reserved_capacity,
                    total_reserved_capacity_gb = format!("{:.2}", total_capacity_gb),
                    capacity_provider_count = provider_count,
                    "Total reserved capacity on chain"
                );

                self.select_validators_for_epoch(current_state);

                // Select active capacity validator for new epoch
                self.select_active_capacity_validator_for_epoch(current_state, new_epoch);

                let blocks_per_epoch = self.protocol_constants().blocks_per_epoch;
                let epoch_record =
                    Self::build_epoch_record(current_state, new_epoch, blocks_per_epoch);
                if let Err(e) = Self::store_epoch_record(current_state, &epoch_record) {
                    handle_fatal_eld_error(e);
                }

                // Update the current epoch value
                current_state.envelope.current_epoch = new_epoch;
            }

            // Prepare validator updates if needed
            if new_epoch > current_epoch {
                let mut updates = Vec::new();

                // Update all validators in the active set with power = 1
                for validator in &current_state.envelope.active_validators {
                    let pk = PublicKey {
                        sum: Some(Sum::Ed25519(validator.public_key.clone())),
                    };
                    let validator_update = ValidatorUpdate {
                        power: 10, // DEV: set based on staking
                        pub_key: Some(pk),
                    };
                    updates.push(validator_update);
                }
                validator_updates = Some(updates);
            } else {
                validator_updates = None;
            }

            // Apply this block's staged PostMessage pins, then advance the frontier.
            // DeliverTx only stages into the envelope; LivePinSet updates here (before Commit).
            // Epoch records leave the trie only when this frontier moves, so remember the old value.
            let frontier_before = current_state.envelope.frontier;
            let dropped_pins = {
                let mut live_pins = match self.live_pins.lock() {
                    Ok(lock) => lock,
                    Err(e) => {
                        handle_fatal_eld_error(e.into());
                    }
                };
                for meta in current_state.envelope.pinboard_meta_cache.values() {
                    let Ok(committed_height) = i64::try_from(meta.committed_height) else {
                        continue;
                    };
                    let Ok(expires_height) = i64::try_from(meta.expires_height) else {
                        continue;
                    };
                    live_pins.insert(committed_height, expires_height, meta.message_id.clone());
                }
                let dropped_pins = live_pins.expire_up_to(new_block_height);
                let candidate = live_pins
                    .oldest_creation_height()
                    .map(|h| h.saturating_sub(1))
                    .unwrap_or(new_block_height);
                if candidate > current_state.envelope.frontier {
                    current_state.envelope.frontier = candidate;
                }
                // A summary is expensive, so report the frontier only when this
                // height is a multiple of the epoch length.
                if new_block_height % self.protocol_constants().blocks_per_epoch == 0 {
                    updated_frontier = current_state.envelope.frontier;
                }
                dropped_pins
            };
            if !dropped_pins.is_empty() {
                let _ = self.pinboard_prune_tx.send(dropped_pins);
            }

            // Drop epoch records only after the frontier moves. An unchanged frontier
            // cannot newly cover an epoch, and the app hash is taken just below.
            // Cap at the two-epoch live-range floor so previous + current epochs stay
            // listed (same rule eld-tendermint uses for summary end_height).
            if current_state.envelope.frontier > frontier_before {
                let blocks_per_epoch = self.protocol_constants().blocks_per_epoch;
                let end_exclusive = current_state.envelope.frontier.saturating_add(1).min(
                    second_to_last_epoch_height(new_block_height, blocks_per_epoch),
                );
                if end_exclusive > 1 {
                    current_state
                        .envelope
                        .prune_data_between(1, end_exclusive, blocks_per_epoch);
                }
            }

            // Calculate app hash before releasing lock (includes frontier when it advanced).
            let app_hash = current_state.envelope.calculate_app_hash();
            current_state.set_app_hash(app_hash);

            // Capture challenger plan only when a new epoch starts (heavy data built after identity check).
            if new_epoch > current_epoch {
                epoch_challenge_plan = current_state
                    .envelope
                    .active_capacity_validator
                    .as_ref()
                    .map(|sv| {
                        (
                            sv.validator_address,
                            sv.challenged_providers.clone(),
                            current_state.envelope.block_height,
                        )
                    });
            }
        }

        if new_epoch > current_epoch {
            if let Some((
                selected_capacity_validator,
                challenged_capacity_provider_ids,
                block_height,
            )) = epoch_challenge_plan
            {
                if self.should_this_node_send_challenges(&selected_capacity_validator) {
                    let providers_data = match self.current_state.lock() {
                        Ok(lock) => match lock.as_ref() {
                            Some(state) => Self::build_challenged_capacity_provider_data(
                                state,
                                &challenged_capacity_provider_ids,
                            ),
                            None => {
                                warn!(
                                    epoch = new_epoch,
                                    "current_state is None; skipping capacity challenges"
                                );
                                Vec::new()
                            }
                        },
                        Err(e) => {
                            warn!(
                                epoch = new_epoch,
                                error = %e,
                                "Failed to lock current_state for capacity challenge data"
                            );
                            Vec::new()
                        }
                    };

                    info!(
                        epoch = new_epoch,
                        selected_capacity_validator = %selected_capacity_validator,
                        challenged_capacity_provider_count = providers_data.len(),
                        "Active capacity validator sending capacity challenges"
                    );
                    match Self::generate_challenges_internal(
                        providers_data,
                        new_epoch,
                        block_height,
                        selected_capacity_validator,
                        self.protocol_constants().chunks_per_challenge,
                    ) {
                        Ok(challenges) => {
                            let challenge_count = challenges.len();
                            tokio::spawn(async move {
                                crate::api::content_channel::send_challenges(&challenges).await;
                            });
                            info!(
                                epoch = new_epoch,
                                challenges = challenge_count,
                                "Capacity challenges handed to a background task"
                            );
                        }
                        Err(e) => {
                            warn!(
                                epoch = new_epoch,
                                error = %e,
                                "Failed to build capacity challenges"
                            );
                        }
                    }
                }
            } else {
                info!(
                    epoch = new_epoch,
                    "No active capacity validator selected for epoch"
                );
            }
        }

        // Create validator updates for Tendermint
        let mut resp = ResponseEndBlock::default();

        if let Some(updates) = validator_updates {
            resp.validator_updates = updates;
        }
        resp.updated_frontier = updated_frontier;

        resp
    }
}

#[cfg(test)]
mod tests {
    use super::{expire_capacity_registrations, second_to_last_epoch_height};
    use ed25519_dalek::SigningKey;
    use eld_app_common::address::Address;
    use eld_app_common::coin::Coin;
    use eld_app_common::public_key::PublicKey;
    use eld_app_common::validator::CapacityValidatorInfo;

    #[test]
    fn second_to_last_epoch_height_tracks_the_previous_epoch_start() {
        assert_eq!(second_to_last_epoch_height(0, 20), 0);
        assert_eq!(second_to_last_epoch_height(19, 20), 0);
        assert_eq!(second_to_last_epoch_height(20, 20), 0);
        assert_eq!(second_to_last_epoch_height(39, 20), 0);
        assert_eq!(second_to_last_epoch_height(40, 20), 20);
        assert_eq!(second_to_last_epoch_height(59, 20), 20);
        assert_eq!(second_to_last_epoch_height(60, 20), 40);
        assert_eq!(second_to_last_epoch_height(45, 10), 30);
        assert_eq!(second_to_last_epoch_height(10, 0), 0);
        assert_eq!(second_to_last_epoch_height(-1, 20), 0);
    }

    fn provider(
        address_byte: u8,
        registered_block: u64,
        registration_duration: u64,
    ) -> CapacityValidatorInfo {
        CapacityValidatorInfo {
            address: Address::from_bytes([address_byte; 20]),
            stake: Coin::zero(),
            public_key: PublicKey::from(
                SigningKey::from_bytes(&[address_byte; 32]).verifying_key(),
            ),
            storage_capacity: 1,
            merkle_root: None,
            seed: None,
            chunk_count: None,
            registered_at: Some(registered_block),
            last_merkle_root_update: None,
            registered_block,
            registration_duration,
            node_id: eld_app_common::NodeId::from_slice(&[address_byte; 20]).expect("node id"),
        }
    }

    #[test]
    fn expire_capacity_registrations_drops_only_past_lease() {
        let active = provider(0x11, 10, 100);
        let expired = provider(0x22, 10, 100);
        let mut validators = vec![active.clone(), expired];

        assert_eq!(expire_capacity_registrations(&mut validators, 110), 0);
        assert_eq!(validators.len(), 2);

        assert_eq!(expire_capacity_registrations(&mut validators, 111), 2);
        assert!(validators.is_empty());

        let mut mixed = vec![provider(0x11, 10, 100), provider(0x22, 1, 5)];
        assert_eq!(expire_capacity_registrations(&mut mixed, 10), 1);
        assert_eq!(mixed.len(), 1);
        assert_eq!(mixed[0].address, active.address);
    }
}
