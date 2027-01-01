//! The client-store view of one live departure, separate from ordinary pairing trust.

use std::sync::Arc;

use cortexkit_fed_client::{
    ClientStore, PeerEpoch, SendLogRow, SettlementTransition, StoreError, StoreIdentity,
    UnrecordedSettlement,
};
use fed_core::cpair::MachineId;
use fed_core::frame::{CallFrameKind, EffectRef};
use fed_core::identity::PublicKey;
use rusqlite::{Connection, OptionalExtension as _, params};

use super::account::Account;
use super::reservations::DepartureAttempt;
use super::{DepartureReservation, LibraryStore, changes, failed, refused};
use crate::Error;
use crate::seal::OpenKey;
use crate::sent::lock;

const ENDED: &str = "the departure no longer grants trust";
const WRONG_PEER: &str = "the departure does not cover this peer";

/// A separate SDK store for a leave-only attempt. Holding it does not keep the reservation alive.
pub struct DepartureView {
    store: Arc<LibraryStore>,
    attempt: DepartureAttempt,
    account: String,
    computer: String,
    fingerprint: String,
}

struct Retained {
    machine_id: Option<MachineId>,
    proof_key: i64,
}

impl LibraryStore {
    /// Opens a scoped view only while the exact reservation grants trust. Join the leave task before releasing it.
    pub fn departure_view(
        self: &Arc<Self>,
        reservation: &DepartureReservation,
    ) -> Result<Option<DepartureView>, Error> {
        if self.is_of_a_demo {
            return Ok(None);
        }
        let Some(attempt) = reservation.attempt_in(self) else {
            return Ok(None);
        };
        let view = DepartureView {
            store: Arc::clone(self),
            attempt,
            account: reservation.account().into(),
            computer: attempt.computer.to_hex(),
            fingerprint: attempt.computer.fingerprint(),
        };
        Ok(view.read_trusted(|_, _| Ok(()))?.map(|()| view))
    }
}

impl DepartureView {
    /// The reserved peer's retained direct addresses, newest first.
    pub fn direct_addresses(&self, peer: PublicKey) -> Result<Vec<String>, StoreError> {
        self.require_peer(peer)?;
        self.trusted(|connection, _| {
            let mut query = connection.prepare(
                "SELECT address FROM departure_addresses WHERE computer = ?1 ORDER BY position",
            )?;
            let found = query.query_map([&self.computer], |row| row.get(0))?;
            Ok(found.collect::<Result<_, _>>()?)
        })
    }

    /// The name of the Android proof key held for this departure, not the current pairing's key.
    pub fn proof_key(&self, peer: PublicKey) -> Result<String, StoreError> {
        self.require_peer(peer)?;
        let number = self.trusted(|_, row| Ok(row.proof_key))?;
        Ok(format!("{}{number}", self.store.beginning()))
    }

    fn with_live<T>(
        &self,
        work: impl FnOnce(&OpenKey) -> Result<Option<T>, Error>,
    ) -> Result<Option<T>, Error> {
        let sent = &self.store.sent;
        sent.with_optional_key(|key| {
            let Some(key) = key else { return Ok(None) };
            // Hold live ownership through the read or commit so release cannot pass it.
            let live = lock(&sent.live_departures);
            if !live.contains(&self.attempt) {
                return Ok(None);
            }
            work(key)
        })
    }

    fn retained(&self, connection: &Connection, key: &OpenKey) -> Result<Option<Retained>, Error> {
        match Account::read(connection, key) {
            Ok(Some(account)) if account.account == self.account => {}
            Ok(_) | Err(Error::SealBroken) => return Ok(None),
            Err(error) => return Err(error),
        }
        let query = "SELECT machine_id, proof_key FROM departures AS d
                     WHERE computer = ?1 AND pairing = ?2 AND attempt = ?3 AND account = ?4
                         AND state = 'in_flight' AND expires_at > ?5
                         AND EXISTS (SELECT 1 FROM release_keys WHERE computer = d.computer
                                     AND number = d.proof_key AND standing IN ('kept', 'offered'))";
        Ok(connection
            .query_row(
                query,
                params![
                    self.computer,
                    self.attempt.pairing,
                    self.attempt.number,
                    self.account,
                    self.store.now()
                ],
                |row| {
                    Ok(Retained {
                        machine_id: row.get(0)?,
                        proof_key: row.get(1)?,
                    })
                },
            )
            .optional()?)
    }

    fn read_trusted<T>(
        &self,
        read: impl FnOnce(&Connection, Retained) -> Result<T, Error>,
    ) -> Result<Option<T>, Error> {
        self.with_live(|key| {
            self.store.sent.file.read(|connection| {
                // The file's read transaction gives the account, departure and addresses one snapshot.
                self.retained(connection, key)?
                    .map(|row| read(connection, row))
                    .transpose()
            })
        })
    }

    fn trusted<T>(
        &self,
        read: impl FnOnce(&Connection, Retained) -> Result<T, Error>,
    ) -> Result<T, StoreError> {
        self.read_trusted(read)
            .map_err(failed)?
            .ok_or_else(|| refused(ENDED))
    }

    fn require_peer(&self, peer: PublicKey) -> Result<(), StoreError> {
        if peer == self.attempt.computer {
            Ok(())
        } else {
            Err(refused(WRONG_PEER))
        }
    }

    fn require_fingerprint(&self, peer: &str) -> Result<(), StoreError> {
        if peer == self.fingerprint {
            Ok(())
        } else {
            Err(refused(WRONG_PEER))
        }
    }

    fn require_effect(&self, effect: &EffectRef) -> Result<(), StoreError> {
        if self.store.effect_belongs_to(effect, &self.fingerprint)? {
            Ok(())
        } else {
            Err(refused(WRONG_PEER))
        }
    }
}

impl ClientStore for DepartureView {
    fn local_identity(&self) -> Result<StoreIdentity, StoreError> {
        self.store.local_identity()
    }

    fn next_sequence(&self) -> Result<u64, StoreError> {
        self.store.next_sequence()
    }

    fn next_catalog_generation(&self) -> Result<u64, StoreError> {
        self.store.next_catalog_generation()
    }

    fn record_intent(
        &self,
        peer: &PeerEpoch,
        effect: &EffectRef,
        module: &str,
        name: &str,
    ) -> Result<(), StoreError> {
        self.require_fingerprint(&peer.fingerprint)?;
        // The SDK passes the full management method here. Recovery can still settle older
        // changes for this computer, but only the leave request may open a new one.
        if (module, name) != ("callosum", "callosum.phone_leave") {
            return Err(refused("a departure can only ask to leave"));
        }
        let Some(number) = self.store.number(effect) else {
            return Err(refused("the change has a number of another store"));
        };
        // Check the account and departure in the same write as the intent. A refusal rolls back
        // the pending writes too, rather than committing anything for a call without trust.
        let recorded = self.with_live(|key| {
            self.store.sent.write(|transaction| {
                if self.retained(transaction, key)?.is_none() {
                    return Err(Error::OldEdition);
                }
                changes::insert_intent(transaction, peer, number, module, name)?;
                Ok(Some(()))
            })
        });
        match recorded {
            Ok(Some(())) => Ok(()),
            Ok(None) | Err(Error::OldEdition) => Err(refused(ENDED)),
            Err(error) => Err(failed(error)),
        }
    }

    fn effect(&self, effect: &EffectRef) -> Result<Option<SendLogRow>, StoreError> {
        self.require_effect(effect)?;
        self.store.effect(effect)
    }

    fn unsettled(&self, peer: &str) -> Result<Vec<SendLogRow>, StoreError> {
        self.require_fingerprint(peer)?;
        self.store.unsettled(peer)
    }

    fn has_unsettled(&self, peer: &str) -> Result<bool, StoreError> {
        self.require_fingerprint(peer)?;
        self.store.has_unsettled(peer)
    }

    fn recorded_sentinel(&self, peer: &str, epoch: &str) -> Result<Option<EffectRef>, StoreError> {
        self.require_fingerprint(peer)?;
        self.store.recorded_sentinel(peer, epoch)
    }

    fn settle_recorded(
        &self,
        effect: &EffectRef,
        kind: CallFrameKind,
        body: &[u8],
        binary: bool,
    ) -> Result<SettlementTransition, StoreError> {
        self.require_effect(effect)?;
        self.store.settle_recorded(effect, kind, body, binary)
    }

    fn settle_without_outcome(
        &self,
        effect: &EffectRef,
        state: UnrecordedSettlement,
    ) -> Result<SettlementTransition, StoreError> {
        self.require_effect(effect)?;
        self.store.settle_without_outcome(effect, state)
    }

    fn poison_epoch(&self, peer: &str, epoch: &str, reason: &str) -> Result<(), StoreError> {
        self.require_fingerprint(peer)?;
        self.store.poison_epoch(peer, epoch, reason)
    }

    fn is_epoch_poisoned(&self, peer: &str, epoch: &str) -> Result<bool, StoreError> {
        self.require_fingerprint(peer)?;
        self.store.is_epoch_poisoned(peer, epoch)
    }

    fn settled_watermark(&self, peer: &str) -> Result<Option<EffectRef>, StoreError> {
        self.require_fingerprint(peer)?;
        self.store.settled_watermark(peer)
    }

    fn is_pinned(&self, peer: PublicKey) -> Result<bool, StoreError> {
        if peer != self.attempt.computer {
            return Ok(false);
        }
        Ok(self.read_trusted(|_, _| Ok(())).map_err(failed)?.is_some())
    }

    fn peer_machine_id(&self, peer: PublicKey) -> Result<Option<MachineId>, StoreError> {
        self.require_peer(peer)?;
        self.trusted(|_, row| Ok(row.machine_id))
    }

    fn keep_first_machine_id(&self, peer: PublicKey, _id: &MachineId) -> Result<(), StoreError> {
        // A hello must not modify the identity of the removed pairing or a new pairing of the same peer.
        self.require_peer(peer)
    }

    fn is_tombstoned(&self, peer: PublicKey) -> Result<bool, StoreError> {
        self.require_peer(peer)?;
        self.store.is_tombstoned(peer)
    }

    fn pin_peer(&self, _peer: PublicKey) -> Result<(), StoreError> {
        Err(refused("a departure cannot pin a peer"))
    }
}
