use std::sync::Arc;

use cortexkit_fed_client::{
    ClientStore, PeerEpoch, SendLogRow, SettlementTransition, StoreError, StoreIdentity,
    UnrecordedSettlement,
};
use fed_core::{
    cpair::MachineId,
    frame::{CallFrameKind, EffectRef},
    identity::PublicKey,
};
use phone_merge::Millis;
use rusqlite::{Connection, OptionalExtension as _, params};

use super::{
    ExactPairing, LibraryStore, adding::check_account, computers, failed, refused, registry,
};
use crate::Error;

/// A store view that can save just the pairing authorized by one acknowledged addition.
pub struct AddPin {
    store: Arc<LibraryStore>,
    account: String,
    request: String,
    computer: PublicKey,
    local: PublicKey,
    machine: MachineId,
    name: String,
    proof: Option<String>,
    watch_removal: bool,
}

/// A take-in that can still be taken back from another device.
pub struct WatchedAddition {
    /// The request whose standing is read from the account service.
    pub request: String,
    /// The local computer key; the request cannot take out another pairing with it.
    pub computer: PublicKey,
    /// When the phone took in this exact pairing, on the clock that survives a restart.
    pub taken_in_at: Millis,
    pairing: i64,
}

impl LibraryStore {
    /// Reads or updates readiness for the same local and remote pairing and the same approval key.
    pub fn add_readiness(
        &self,
        exact: &ExactPairing,
        remote: &str,
        account: &str,
        approval_key: &str,
        write: Option<bool>,
    ) -> Result<Option<bool>, Error> {
        use super::bindings::{PairingBinding, read_binding};
        if self.sent.identity().name != exact.file_name {
            return Ok(None);
        }
        self.sent.with_key(|key| {
            if let Some(ready) = write {
                self.sent.write_isolated(|transaction| {
                    check_account(transaction, key, account)?;
                    if read_binding(transaction, exact.computer, exact.number)? != PairingBinding::Bound(remote.to_owned()) { return Ok(None); }
                    transaction.execute("INSERT INTO add_readiness (pairing, remote, account, approval_key, ready) VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT(pairing) DO UPDATE SET remote = excluded.remote, account = excluded.account, approval_key = excluded.approval_key, ready = excluded.ready", params![exact.number, remote, account, approval_key, ready])?;
                    Ok(Some(ready))
                })
            } else {
                self.sent.file.read(|connection| {
                    check_account(connection, key, account)?;
                    if read_binding(connection, exact.computer, exact.number)? != PairingBinding::Bound(remote.to_owned()) { return Ok(None); }
                    Ok(connection.query_row("SELECT ready FROM add_readiness WHERE pairing = ?1 AND remote = ?2 AND account = ?3 AND approval_key = ?4", params![exact.number, remote, account, approval_key], |row| row.get(0)).optional()?)
                })
            }
        })
    }

    /// Binds the SDK's pin write to this account and the facts from its acknowledged exchange.
    pub fn add_pin(
        self: &Arc<Self>,
        account: String,
        request: String,
        local: PublicKey,
        computer: cortexkit_fed_client::added_computer::AddedComputer,
        proof: Option<String>,
    ) -> AddPin {
        AddPin {
            store: self.clone(),
            account,
            request,
            local,
            computer: computer.key,
            machine: computer.machine_id,
            name: computer.name,
            proof,
            watch_removal: false,
        }
    }

    /// Reads the take-ins that still need their standing checked with the account service.
    pub fn watched_additions(&self, account: &str) -> Result<Vec<WatchedAddition>, Error> {
        self.sent.with_key(|key| self.sent.file.read(|connection| {
            check_account(connection, key, account)?;
            let mut query = connection.prepare("SELECT a.request, c.key, a.taken_in_at, a.pairing FROM added_pairings a JOIN computers c ON c.number = a.pairing WHERE a.account = ?1 AND a.taken_in_at IS NOT NULL AND c.removed_by_computer = 0")?;
            let rows = query.query_map([account], |row| Ok((row.get(0)?, row.get::<_, String>(1)?, row.get(2)?, row.get(3)?)))?;
            rows.map(|row| {
                let (request, key, taken_in_at, pairing) = row?;
                Ok(WatchedAddition { request, computer: computers::saved_key(&key)?, taken_in_at, pairing })
            }).collect()
        }))
    }

    /// Stops watching only the pairing that was read before calling the service.
    /// Returns whether that pairing was taken out.
    pub fn finish_watched_addition(
        &self,
        account: &str,
        watched: &WatchedAddition,
        take_out: bool,
    ) -> Result<bool, Error> {
        self.sent.with_key(|key| self.sent.write_isolated(|transaction| {
            check_account(transaction, key, account)?;
            let found = transaction.execute(
                "UPDATE added_pairings SET taken_in_at = NULL WHERE request = ?1 AND account = ?2 AND pairing = ?3 AND taken_in_at = ?4",
                params![watched.request, account, watched.pairing, watched.taken_in_at],
            )? == 1;
            if found && take_out {
                computers::end_pairing(transaction, watched.computer)?;
                return Ok(true);
            }
            Ok(false)
        }))
    }

    /// The current local pin created by this request, not another pairing with the same computer.
    pub fn added_pairing(&self, account: &str, request: &str) -> Result<Option<PublicKey>, Error> {
        self.sent.with_key(|key| {
            self.sent.file.read(|connection| {
                check_account(connection, key, account)?;
                let found = added_key(connection, account, request)?;
                found.map(|text| computers::saved_key(&text)).transpose()
            })
        })
    }

    /// Local pins created by an addition that have not yet connected.
    pub fn unconnected_additions(&self, account: &str) -> Result<Vec<(String, PublicKey)>, Error> {
        self.sent.with_key(|key| self.sent.file.read(|connection| {
            check_account(connection, key, account)?;
            let mut query = connection.prepare("SELECT a.request, c.key FROM added_pairings a JOIN computers c ON c.number = a.pairing WHERE a.account = ?1 AND a.connected = 0 AND c.removed_by_computer = 0 ORDER BY c.number")?;
            let rows = query.query_map([account], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?;
            rows.map(|row| {
                let (request, key) = row?;
                Ok((request, computers::saved_key(&key)?))
            }).collect()
        }))
    }

    /// End only the pairing this addition put in place. The comparison and teardown are one write.
    pub fn end_added_pairing(
        &self,
        account: &str,
        request: &str,
        expected: Option<PublicKey>,
    ) -> Result<bool, Error> {
        self.sent.with_key(|key| {
            self.sent.write_isolated(|transaction| {
                check_account(transaction, key, account)?;
                let Some(text) = added_key(transaction, account, request)? else {
                    return Ok(false);
                };
                let computer = computers::saved_key(&text)?;
                if expected.is_some_and(|expected| expected != computer) {
                    return Ok(false);
                }
                computers::end_pairing(transaction, computer)?;
                Ok(true)
            })
        })
    }

    /// Records that an authenticated session for this exact pin has connected at least once.
    pub fn added_pairing_connected(&self, exact: &ExactPairing) -> Result<Option<String>, Error> {
        if self.sent.identity().name != exact.file_name {
            return Ok(None);
        }
        self.sent.write_isolated(|transaction| {
            Ok(transaction.query_row("UPDATE added_pairings SET connected = 1 WHERE pairing IN (SELECT number FROM computers WHERE number = ?1 AND key = ?2 AND removed_by_computer = 0) RETURNING request", params![exact.number, exact.computer.to_hex()], |row| row.get(0)).optional()?)
        })
    }

    /// Whether this exact pairing was made by an addition and has never connected.
    pub fn added_pairing_unconnected(&self, exact: &ExactPairing) -> Result<bool, Error> {
        if self.sent.identity().name != exact.file_name {
            return Ok(false);
        }
        self.sent.file.read(|connection| Ok(connection.query_row(
            "SELECT EXISTS (SELECT 1 FROM added_pairings a JOIN computers c ON c.number = a.pairing WHERE a.connected = 0 AND c.number = ?1 AND c.key = ?2 AND c.removed_by_computer = 0)", params![exact.number, exact.computer.to_hex()], |row| row.get(0))?))
    }

    /// Release only an unused, offered addition proof from this file.
    pub fn drop_add_proof(&self, account: &str, name: &str) -> Result<(), Error> {
        let Some(number) = self.number_of(name) else {
            return Ok(());
        };
        self.sent.with_key(|key| self.sent.write_isolated(|transaction| {
            check_account(transaction, key, account)?;
            transaction.execute("UPDATE release_keys SET standing = 'to_delete' WHERE number = ?1 AND standing = 'offered' AND number IN (SELECT proof FROM add_proof_offers WHERE account = ?2)", params![number, account])?;
            Ok(())
        }))
    }

    /// Retire speculative addition keys after a restart, except the alias supplied in `kept`.
    pub fn retire_unclaimed_add_proofs(
        &self,
        account: &str,
        kept: Option<&str>,
    ) -> Result<bool, Error> {
        let kept = kept.and_then(|name| self.number_of(name));
        self.sent.with_key(|key| self.sent.write_isolated(|transaction| {
            check_account(transaction, key, account)?;
            Ok(transaction.execute("UPDATE release_keys SET standing = 'to_delete' WHERE standing = 'offered' AND number IS NOT ?1 AND number IN (SELECT proof FROM add_proof_offers)", [kept])? != 0)
        }))
    }
}

fn added_key(
    connection: &Connection,
    account: &str,
    request: &str,
) -> Result<Option<String>, Error> {
    Ok(connection.query_row("SELECT c.key FROM added_pairings a JOIN computers c ON c.number = a.pairing WHERE a.account = ?1 AND a.request = ?2", params![account, request], |row| row.get(0)).optional()?)
}

impl AddPin {
    /// Also watch for a service cancellation after the new computer is taken in.
    pub fn watch_removal(mut self) -> Self {
        self.watch_removal = true;
        self
    }

    fn save(&self, peer: PublicKey) -> Result<(), Error> {
        if self.store.is_of_a_demo
            || peer != self.computer
            || peer == self.local
            || !super::bindings::valid_id(&self.request)
        {
            return Err(Error::OldEdition);
        }
        let peer = self.computer;
        let text = peer.to_hex();
        self.store.sent.with_key(|key| self.store.sent.write_isolated(|transaction| {
            check_account(transaction, key, &self.account)?;
            if registry::is_removed(transaction, peer)? { return Err(Error::OldEdition); }
            if let Some(added) = added_key(transaction, &self.account, &self.request)? {
                return if added == text && computers::is_paired(transaction, peer)? { Ok(()) } else { Err(Error::OldEdition) };
            }
            let proof = self.proof.as_ref().map(|name| self.store.number_of(name).ok_or(Error::OldEdition)).transpose()?;
            if computers::is_paired(transaction, peer)? {
                if let Some(proof) = proof {
                    transaction.execute("UPDATE release_keys SET standing = 'to_delete' WHERE computer = ?1 AND number = ?2 AND standing = 'offered' AND number IN (SELECT proof FROM add_proof_offers WHERE account = ?3)", params![text, proof, self.account])?;
                }
                return Ok(());
            }
            if let Some(proof) = proof {
                let kept = transaction.execute("UPDATE release_keys SET standing = 'kept' WHERE computer = ?1 AND number = ?2 AND standing = 'offered' AND number IN (SELECT proof FROM add_proof_offers WHERE account = ?3)", params![text, proof, self.account])?;
                if kept != 1 { return Err(Error::OldEdition); }
            }
            let at = self.store.now();
            computers::pair(transaction, peer, Some(&self.machine), at)?;
            transaction.execute("UPDATE computers SET name = ?2 WHERE key = ?1 AND name IS NULL", params![text, self.name])?;
            transaction.execute("INSERT INTO added_pairings (request, account, pairing, taken_in_at) SELECT ?1, ?2, number, ?4 FROM computers WHERE key = ?3", params![self.request, self.account, text, self.watch_removal.then_some(at)])?;
            Ok(())
        }))
    }
}

fn not_a_session<T>() -> Result<T, StoreError> {
    Err(refused("an addition can only save its acknowledged pin"))
}

impl ClientStore for AddPin {
    fn local_identity(&self) -> Result<StoreIdentity, StoreError> {
        not_a_session()
    }
    fn next_sequence(&self) -> Result<u64, StoreError> {
        not_a_session()
    }
    fn next_catalog_generation(&self) -> Result<u64, StoreError> {
        not_a_session()
    }
    fn record_intent(
        &self,
        _: &PeerEpoch,
        _: &EffectRef,
        _: &str,
        _: &str,
    ) -> Result<(), StoreError> {
        not_a_session()
    }
    fn effect(&self, _: &EffectRef) -> Result<Option<SendLogRow>, StoreError> {
        not_a_session()
    }
    fn unsettled(&self, _: &str) -> Result<Vec<SendLogRow>, StoreError> {
        not_a_session()
    }
    fn has_unsettled(&self, _: &str) -> Result<bool, StoreError> {
        not_a_session()
    }
    fn recorded_sentinel(&self, _: &str, _: &str) -> Result<Option<EffectRef>, StoreError> {
        not_a_session()
    }
    fn settle_recorded(
        &self,
        _: &EffectRef,
        _: CallFrameKind,
        _: &[u8],
        _: bool,
    ) -> Result<SettlementTransition, StoreError> {
        not_a_session()
    }
    fn settle_without_outcome(
        &self,
        _: &EffectRef,
        _: UnrecordedSettlement,
    ) -> Result<SettlementTransition, StoreError> {
        not_a_session()
    }
    fn poison_epoch(&self, _: &str, _: &str, _: &str) -> Result<(), StoreError> {
        not_a_session()
    }
    fn is_epoch_poisoned(&self, _: &str, _: &str) -> Result<bool, StoreError> {
        not_a_session()
    }
    fn settled_watermark(&self, _: &str) -> Result<Option<EffectRef>, StoreError> {
        not_a_session()
    }

    fn is_pinned(&self, peer: PublicKey) -> Result<bool, StoreError> {
        // Even a repeat needs to check within the transaction: an unrelated pin
        // can appear in the meantime, and the unused proof then needs releasing.
        if peer == self.computer {
            Ok(false)
        } else {
            not_a_session()
        }
    }

    fn is_tombstoned(&self, peer: PublicKey) -> Result<bool, StoreError> {
        if peer != self.computer {
            return not_a_session();
        }
        self.store.is_tombstoned(peer)
    }

    fn pin_peer(&self, peer: PublicKey) -> Result<(), StoreError> {
        self.save(peer).map_err(failed)
    }
}
