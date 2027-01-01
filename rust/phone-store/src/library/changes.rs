//! The send log. It decides whether a change runs exactly once.

use cortexkit_fed_client::{
    ClientStore, PeerEpoch, SendLogRow, SendLogState, SettlementTransition, StoreError,
    StoreIdentity, UnrecordedSettlement,
};
use fed_core::cpair::MachineId;
use fed_core::frame::{CallFrameKind, EffectRef};
use fed_core::identity::PublicKey;
use hmac::{Hmac, Mac as _};
use rusqlite::{Connection, OptionalExtension as _, Row, Transaction, params};
use sha2::{Digest as _, Sha256};
use zeroize::Zeroizing;

use super::{LibraryStore, REMOVED, computers, failed, refused, registry};
use crate::error::Error;
use crate::identity::Counter;
use crate::seal::{OpenKey, Place, fill_with_random};
use crate::sent::lock;

/// The columns of a line without the body of its answer, which only [`ClientStore::effect`] needs.
const WITHOUT_BODY: &str =
    "SELECT number, incarnation, epoch, state, kind, is_binary, NULL FROM effects";
const WITH_BODY: &str =
    "SELECT number, incarnation, epoch, state, kind, is_binary, body FROM effects";

/// The operations whose answers are never written, not even for a moment. **An answer that a person doesn't expect in a file has to
/// have a line here before the app calls its operation.**
///
/// - `realtime.tool_call`: what the voice of a call is told. That can be anything that the person's agent knows about them, and nothing
///   that is said on a call stays on the phone.
///
/// The library allows that for chosen operations, as long as the kind of the end and a digest stay ([`ClientStore`], "What a store may
/// forget"): with those two, the same end coming twice still differs from another one. The caller gets the answer from memory. Only when
/// the connection ends between the two does it hear [`AnswerLeftOut`](cortexkit_fed_client::UnknownCause::AnswerLeftOut): the change has
/// run, and its answer is gone. So the operation has to be one whose service gives the same answer again.
const WITHOUT_THEIR_ANSWERS: [(&str, &str); 1] = [("colliculus", "realtime.tool_call")];

/// The key for [`Answer::keyed_digest`].
pub(super) const DIGEST_KEY: Place<'static> = Place {
    table: "digest_key",
    column: "content",
    row: "1",
};

/// How a change has ended.
struct End<'a> {
    state: &'static str,
    answer: Option<Answer<'a>>,
}

struct Answer<'a> {
    kind: &'static str,
    body: &'a [u8],
    is_binary: bool,
}

impl Answer<'_> {
    /// What two equal ends have in common. It stays when the body goes.
    ///
    /// `is_binary` isn't part of it: when the library asks a computer once more about an old change, it doesn't learn that
    /// flag and sets another one for the same answer.
    fn digest(&self) -> [u8; 32] {
        let mut digest = Sha256::new();
        digest.update((self.kind.len() as u64).to_be_bytes());
        digest.update(self.kind);
        digest.update(self.body);
        digest.finalize().into()
    }

    /// The same for an answer that isn't written. A few words can be found by trying: whoever has the file could work out the digest of
    /// each sentence that they expect. So this one needs a key that lies sealed.
    fn keyed_digest(&self, key: &[u8]) -> [u8; 32] {
        let mut digest = Hmac::<Sha256>::new_from_slice(key).expect("a key of any length is good");
        digest.update(&(self.kind.len() as u64).to_be_bytes());
        digest.update(self.kind.as_bytes());
        digest.update(self.body);
        digest.finalize().into_bytes().into()
    }
}

/// The key for the digests of answers that aren't written. It's made for the first of them.
fn digest_key(transaction: &Transaction, open: &OpenKey) -> Result<Zeroizing<Vec<u8>>, Error> {
    let query = "SELECT content FROM digest_key";
    let sealed: Option<Vec<u8>> = transaction
        .query_row(query, [], |row| row.get(0))
        .optional()?;
    match sealed.map(|sealed| open.open(&DIGEST_KEY, &sealed)) {
        // With a new one, only the same answer coming twice isn't recognised any more.
        None | Some(Err(Error::SealBroken)) => {}
        Some(key) => return key,
    }
    let mut key = Zeroizing::new(vec![0; 32]);
    fill_with_random(&mut key)?;
    transaction.execute(
        "REPLACE INTO digest_key (id, content) VALUES (1, ?1)",
        [open.seal(&DIGEST_KEY, &key)?],
    )?;
    Ok(key)
}

impl LibraryStore {
    /// The number of a change of this store. `None` if it isn't one: a file has one incarnation as long as it lives.
    pub(super) fn number(&self, effect: &EffectRef) -> Option<i64> {
        (effect.incarnation == self.sent.identity().name)
            .then(|| i64::try_from(effect.seq).ok())
            .flatten()
    }

    fn effect_ref(&self, number: Option<i64>) -> Option<EffectRef> {
        number.map(|number| EffectRef {
            incarnation: self.sent.identity().name,
            seq: number.cast_unsigned(),
        })
    }

    fn line(&self, row: &Row) -> Result<SendLogRow, Error> {
        let state: String = row.get(3)?;
        Ok(SendLogRow {
            incarnation: self.sent.identity().name,
            seq: row.get::<_, i64>(0)?.cast_unsigned(),
            peer_incarnation: Some(row.get(1)?),
            peer_ledger_epoch: Some(row.get(2)?),
            state: match state.as_str() {
                "open" => SendLogState::Unsettled,
                "recorded" => SendLogState::Recorded {
                    kind: row.get(4)?,
                    binary: row.get(5)?,
                    body: row.get(6)?,
                },
                "not_sent" => SendLogState::NotSent,
                "ambiguous" => SendLogState::Ambiguous,
                _ => return Err(Error::Damaged),
            },
        })
    }

    /// The one place where a change gets its end. The first end wins.
    fn settle(
        &self,
        effect: &EffectRef,
        end: &End<'_>,
    ) -> Result<SettlementTransition, StoreError> {
        let Some(number) = self.number(effect) else {
            return Ok(SettlementTransition::Conflict);
        };
        // Before the write, because `tidy` may run on another thread right behind it.
        lock(&self.settled_here).insert(number, (self.steady)());
        let transition = self.sent.write(|transaction| {
            type Known = (String, Option<[u8; 32]>, String, String);
            let known: Option<Known> = transaction
                .query_row(
                    "SELECT state, digest, module, name FROM effects WHERE number = ?1",
                    [number],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                )
                .optional()?;
            let Some((state, kept, module, name)) = known else {
                return Ok(SettlementTransition::Conflict);
            };
            // By the operation, and never by what the answer looks like.
            let is_left_out = WITHOUT_THEIR_ANSWERS.contains(&(&*module, &*name));
            let answer = end.answer.as_ref();
            let digest = match answer {
                Some(answer) if is_left_out => {
                    let key = (self.sent).with_key(|open| digest_key(transaction, open))?;
                    Some(answer.keyed_digest(&key))
                }
                answer => answer.map(Answer::digest),
            };
            if state != "open" {
                return Ok(if state == end.state && kept == digest {
                    SettlementTransition::AlreadyTerminal
                } else {
                    SettlementTransition::Conflict
                });
            }
            transaction.execute(
                "UPDATE effects
                 SET state = ?2, settled_at = ?3, kind = ?4, is_binary = ?5, digest = ?6, body = ?7
                 WHERE number = ?1",
                params![
                    number,
                    end.state,
                    self.now(),
                    answer.map(|answer| answer.kind),
                    answer.map(|answer| answer.is_binary),
                    digest,
                    answer.filter(|_| !is_left_out).map(|answer| answer.body),
                ],
            )?;
            Ok(SettlementTransition::Applied)
        });
        transition.map_err(failed)
    }

    fn ask<T>(&self, ask: impl FnOnce(&Connection) -> Result<T, Error>) -> Result<T, StoreError> {
        self.sent.file.read(ask).map_err(failed)
    }

    pub(super) fn effect_belongs_to(
        &self,
        effect: &EffectRef,
        peer: &str,
    ) -> Result<bool, StoreError> {
        let Some(number) = self.number(effect) else {
            return Ok(false);
        };
        // A row's peer never changes, and its number is never reused even after cleanup removes it.
        self.ask(|connection| {
            let query =
                "SELECT EXISTS (SELECT 1 FROM effects WHERE number = ?1 AND fingerprint = ?2)";
            Ok(connection.query_row(query, params![number, peer], |row| row.get(0))?)
        })
    }
}

impl ClientStore for LibraryStore {
    fn local_identity(&self) -> Result<StoreIdentity, StoreError> {
        // It was on the storage before the file was used for anything, and it's in memory since.
        let identity = self.sent.identity();
        Ok(StoreIdentity {
            incarnation: identity.name,
            ledger_epoch: identity.epoch,
        })
    }

    fn next_sequence(&self) -> Result<u64, StoreError> {
        self.sent.next_number(Counter::Changes).map_err(failed)
    }

    fn next_catalog_generation(&self) -> Result<u64, StoreError> {
        self.sent.next_number(Counter::Catalogs).map_err(failed)
    }

    fn record_intent(
        &self,
        peer: &PeerEpoch,
        effect: &EffectRef,
        module: &str,
        name: &str,
    ) -> Result<(), StoreError> {
        let Some(number) = self.number(effect) else {
            return Err(refused("the change has a number of another store"));
        };
        let written = self
            .sent
            .write(|transaction| insert_intent(transaction, peer, number, module, name));
        written.map_err(failed)
    }

    fn effect(&self, effect: &EffectRef) -> Result<Option<SendLogRow>, StoreError> {
        let Some(number) = self.number(effect) else {
            return Ok(None);
        };
        self.ask(|connection| {
            let mut statement = connection.prepare(&format!("{WITH_BODY} WHERE number = ?1"))?;
            let mut rows = statement.query([number])?;
            rows.next()?.map(|row| self.line(row)).transpose()
        })
    }

    fn unsettled(&self, peer: &str) -> Result<Vec<SendLogRow>, StoreError> {
        self.ask(|connection| {
            let mut statement = connection.prepare(&format!(
                "{WITHOUT_BODY} WHERE fingerprint = ?1 AND state = 'open' ORDER BY number"
            ))?;
            let mut rows = statement.query([peer])?;
            let mut open = Vec::new();
            while let Some(row) = rows.next()? {
                open.push(self.line(row)?);
            }
            Ok(open)
        })
    }

    fn has_unsettled(&self, peer: &str) -> Result<bool, StoreError> {
        self.ask(|connection| {
            let query =
                "SELECT EXISTS (SELECT 1 FROM effects WHERE fingerprint = ?1 AND state = 'open')";
            Ok(connection.query_row(query, [peer], |row| row.get(0))?)
        })
    }

    fn recorded_sentinel(&self, peer: &str, epoch: &str) -> Result<Option<EffectRef>, StoreError> {
        let number = self.ask(|connection| {
            let query = "SELECT max(number) FROM effects
                         WHERE fingerprint = ?1 AND epoch = ?2 AND state = 'recorded'";
            Ok(connection.query_row(query, [peer, epoch], |row| row.get(0))?)
        })?;
        Ok(self.effect_ref(number))
    }

    fn settle_recorded(
        &self,
        effect: &EffectRef,
        kind: CallFrameKind,
        body: &[u8],
        binary: bool,
    ) -> Result<SettlementTransition, StoreError> {
        let answer = Answer {
            kind: kind.as_str(),
            body,
            is_binary: binary,
        };
        let end = End {
            state: "recorded",
            answer: Some(answer),
        };
        self.settle(effect, &end)
    }

    fn settle_without_outcome(
        &self,
        effect: &EffectRef,
        state: UnrecordedSettlement,
    ) -> Result<SettlementTransition, StoreError> {
        let end = End {
            state: match state {
                UnrecordedSettlement::NotSent => "not_sent",
                UnrecordedSettlement::Ambiguous => "ambiguous",
            },
            answer: None,
        };
        self.settle(effect, &end)
    }

    fn poison_epoch(&self, peer: &str, epoch: &str, reason: &str) -> Result<(), StoreError> {
        let written = self.sent.write(|transaction| {
            transaction.execute(
                "INSERT INTO poisons (fingerprint, epoch, reason) VALUES (?1, ?2, ?3)
                 ON CONFLICT DO NOTHING",
                [peer, epoch, reason],
            )?;
            Ok(())
        });
        written.map_err(failed)
    }

    fn is_epoch_poisoned(&self, peer: &str, epoch: &str) -> Result<bool, StoreError> {
        self.ask(|connection| {
            let query =
                "SELECT EXISTS (SELECT 1 FROM poisons WHERE fingerprint = ?1 AND epoch = ?2)";
            Ok(connection.query_row(query, [peer, epoch], |row| row.get(0))?)
        })
    }

    fn settled_watermark(&self, peer: &str) -> Result<Option<EffectRef>, StoreError> {
        let number = self.ask(|connection| {
            // One statement, so that a change that is recorded meanwhile can't come in between.
            let query = "SELECT max(number) FROM effects WHERE fingerprint = ?1 AND number < ifnull(
                             (SELECT min(number) FROM effects WHERE fingerprint = ?1 AND state = 'open'),
                             9223372036854775807)";
            Ok(connection.query_row(query, [peer], |row| row.get(0))?)
        })?;
        Ok(self.effect_ref(number))
    }

    fn is_pinned(&self, peer: PublicKey) -> Result<bool, StoreError> {
        self.ask(|connection| computers::is_paired(connection, peer))
    }

    fn peer_machine_id(&self, peer: PublicKey) -> Result<Option<MachineId>, StoreError> {
        self.ask(|connection| {
            let query = "SELECT machine_id FROM computers WHERE key = ?1";
            let id = connection.query_row(query, [peer.to_hex()], |row| row.get(0));
            Ok(id.optional()?.flatten())
        })
    }

    /// Mostly it changes nothing, and then nothing is written: the library calls it after each hello of a computer without an id, and a cheap
    /// phone feels each write.
    fn keep_first_machine_id(&self, peer: PublicKey, id: &MachineId) -> Result<(), StoreError> {
        let kept = self.sent.write(|transaction| {
            transaction.execute(
                "UPDATE computers SET machine_id = ?2 WHERE key = ?1 AND machine_id IS NULL",
                params![peer.to_hex(), id],
            )?;
            Ok(())
        });
        kept.map_err(failed)
    }

    fn is_tombstoned(&self, peer: PublicKey) -> Result<bool, StoreError> {
        self.ask(|connection| registry::is_removed(connection, peer))
    }

    fn pin_peer(&self, peer: PublicKey) -> Result<(), StoreError> {
        let at = self.now();
        let pinned = self.sent.write(|transaction| {
            if registry::is_removed(transaction, peer)? {
                return Ok(false);
            }
            // This is how a pairing by a code on the screen ends. It names no machine, and the first hello after it does.
            computers::pair(transaction, peer, None, at)?;
            Ok(true)
        });
        if pinned.map_err(failed)? {
            Ok(())
        } else {
            Err(refused(REMOVED))
        }
    }
}

pub(super) fn insert_intent(
    transaction: &Transaction<'_>,
    peer: &PeerEpoch,
    number: i64,
    module: &str,
    name: &str,
) -> Result<(), Error> {
    // The table rejects a number that already has an effects row.
    transaction.execute(
        "INSERT INTO effects (number, fingerprint, incarnation, epoch, module, name, state)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'open')",
        params![
            number,
            peer.fingerprint,
            peer.incarnation,
            peer.ledger_epoch,
            module,
            name
        ],
    )?;
    Ok(())
}
