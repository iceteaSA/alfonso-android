//! `sent.db`: what the person has written, chosen or sent.

use std::collections::BTreeSet;
use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};

use cortexkit_store::Migration;
use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_views::{BellOrder, FilterValue};
use rusqlite::{Connection, OptionalExtension as _, Transaction, params};

use crate::cache::Cache;
use crate::commands::WaitingEnd;
use crate::error::{Error, NotOpened, Unusable};
use crate::file::{Commit, File, Folder, Shape, read_all};
use crate::identity::{Counter, Identity, Line, Numbers, WrappedKey};
use crate::library::{AddRunRow, KeyListRow, LiveDepartures, Membership, read_members};
use crate::owed::{self, OwedThing};
use crate::seal::{OpenKey, Place};
use crate::sort::ForSent;
use crate::{calls, features, hires, quiet, records, vault, words};

pub(crate) const SENT: Shape = Shape {
    file: "sent.db",
    versions_of: "sent",
    // Test builds can already hold unsent messages. Leave earlier versions intact. To add a column, recreate the table and
    // copy the rows: ALTER TABLE can leave SQL that no migration contains, and each opening compares the texts. Create new
    // tables last so they can reuse the pages the old ones leave.
    migrations: &[
        Migration {
            version: 1,
            statements: include_str!("sent-1.sql"),
        },
        Migration {
            version: 2,
            statements: include_str!("sent-2.sql"),
        },
        Migration {
            version: 3,
            statements: include_str!("sent-3.sql"),
        },
        Migration {
            version: 4,
            statements: include_str!("sent-4.sql"),
        },
        Migration {
            version: 5,
            statements: include_str!("sent-5.sql"),
        },
    ],
    commit: Commit::OnStorage,
    every_row: Some(|connection| read_everything(connection).map(|_| ())),
};

/// The next `sent.db` while it's made. It takes the place of the old one only when it's complete.
const NEXT: Shape = Shape {
    file: "sent-next.db",
    ..SENT
};

/// What each table holds, for reading all of it once. A column that isn't there any more shows itself, too.
const EVERYTHING: [&str; 59] = [
    "SELECT request, account, pairing, connected, taken_in_at FROM added_pairings",
    "SELECT pairing, remote, account, approval_key, ready FROM add_readiness",
    "SELECT proof, account FROM add_proof_offers",
    "SELECT reason, file FROM put_aside",
    "SELECT note FROM signed_out",
    "SELECT name, value FROM settings",
    "SELECT computer FROM quiet_computers",
    "SELECT position, fonso FROM dock",
    "SELECT kind, id, computer, text, at, edition, cursor, spoken, answers, urgent FROM drafts",
    "SELECT edition FROM last_edition",
    "SELECT question, computer, content, at, recordings FROM answers",
    "SELECT document, computer, fonso, record FROM notes",
    "SELECT id, kind, computer, started_at, reply, ended_at FROM commands",
    "SELECT digest, at FROM used_codes",
    "SELECT number, fingerprint, incarnation, epoch, module, name, state, settled_at, kind, is_binary, digest, body
     FROM effects",
    "SELECT fingerprint, epoch, reason FROM poisons",
    "SELECT number, key, name, machine_id, paired_at, removed_by_computer FROM computers",
    "SELECT number, computer, address FROM addresses",
    "SELECT computer, record FROM pairings",
    "SELECT account, computer, content FROM registry",
    "SELECT computer, account, generation, lineage FROM tombstones",
    "SELECT computer, account, lineage FROM joined_again",
    "SELECT content, known_name, refused_name FROM account",
    "SELECT content FROM account_address",
    "SELECT content, good_until FROM sign_in_begun",
    "SELECT name, content FROM enrollment",
    "SELECT root_id, root_key, slot, sequence, digest, envelope FROM signing_key_lists",
    "SELECT key, challenge FROM enrollment_submissions",
    "SELECT content FROM device_key",
    "SELECT public, secret, standing FROM alert_keys",
    "SELECT number, computer, challenge, standing FROM release_keys",
    "SELECT content FROM approval_key",
    "SELECT content FROM tap_key",
    "SELECT number, at, content FROM seen_notices",
    "SELECT id, record, spoken FROM outbox",
    "SELECT id, record FROM recordings",
    "SELECT computer, fonso, record FROM word_lists",
    "SELECT id, kind, owner, position, stored_as, name, mime, size, sha256, long_side, upload FROM message_files",
    "SELECT number, at, sent FROM shares",
    "SELECT kind, id, at FROM written_to",
    "SELECT computer, key, content, since FROM owed",
    "SELECT computer, card, round, vault, content FROM vault_answers",
    "SELECT computer, key, content FROM signed_records",
    "SELECT key, computer, content FROM hires",
    "SELECT content FROM deposit_key",
    "SELECT press, computer, fingerprint, since, until, mixed_from, record FROM kept_runs",
    "SELECT feature, key, computer, value FROM kept_for_features",
    "SELECT feature, key, computer, value FROM sealed_for_features",
    "SELECT content FROM digest_key",
    "SELECT call, computer, content, since FROM call_ends",
    "SELECT pairing, remote_id, conflicted FROM pairing_bindings",
    "SELECT computer, pairing, remote_id, machine_id, account, proof_key, expires_at, state, attempt FROM departures",
    "SELECT computer, position, address FROM departure_addresses",
    "SELECT id, account, content FROM checklists",
    "SELECT digest, started_at, outcome FROM add_runs",
    "SELECT id, revision FROM last_add_revision",
    "SELECT id, account, phase, revision, content FROM current_add",
    "SELECT request, account, content FROM noticed_additions",
    "SELECT id, account, joined_at, since, marks, answered FROM additions_read",
];

/// Where the proof of the right key stands.
const KEY_PROOF: Place<'static> = Place {
    table: "identity",
    column: "key_proof",
    row: "1",
};

/// `sent.db`, open.
///
/// **Every change is on the storage before its function returns**, unless the function says otherwise. A cheap phone
/// needs 5 to 50 ms for that, so call nothing that changes something from the thread that draws or the one that decides.
/// Reading waits for no change.
///
/// When the storage is full, `cache.db` is deleted and the change is tried once more, before [`Error::Full`] is returned.
///
/// It may be shared between threads.
pub struct Sent {
    pub(crate) file: File,
    folder: Arc<Folder>,
    cache: Arc<Cache>,
    /// The line as it is on the disk, and the numbers it allows. Held during a change of the line.
    line: Mutex<(Line, Numbers)>,
    key: RwLock<Option<OpenKey>>,
    /// Shared by every library over this open file, but not carried over to a reopen.
    pub(crate) live_departures: Arc<LiveDepartures>,
    /// Whether somebody may send departures from this open file now, see `LibraryStore::own_departures`.
    pub(crate) departures_owned: Arc<AtomicBool>,
    /// What goes along with the next write, in the order in which it came.
    pub(crate) waiting: Mutex<Vec<Waiting>>,
    /// The names of files that have no line any more and that nobody has asked for yet.
    pub(crate) freed: Mutex<Vec<String>>,
}

/// Something small that isn't worth a write of its own.
#[derive(Clone)]
pub(crate) enum Waiting {
    End(WaitingEnd),
    Owed(OwedThing),
    NotOwed(ComputerKey, String),
}

impl Waiting {
    fn write(&self, transaction: &Transaction) -> Result<(), Error> {
        match self {
            Self::End(end) => end.write(transaction),
            Self::Owed(owed) => owed::write(transaction, owed),
            Self::NotOwed(computer, key) => owed::delete(transaction, computer, key),
        }
    }

    pub fn end(&self) -> Option<&WaitingEnd> {
        match self {
            Self::End(end) => Some(end),
            Self::Owed(_) | Self::NotOwed(..) => None,
        }
    }
}

/// What an open file gives at once, beside itself.
pub(crate) struct Found {
    pub settings: Settings,
    pub membership: Membership,
    pub put_aside: Option<PutAside>,
    pub signed_out: Option<String>,
}

/// The settings that the person has chosen, as far as the pages want them back at the start.
#[derive(Default)]
pub(crate) struct Settings {
    pub dock: Vec<FonsoId>,
    pub chosen: Option<FonsoId>,
    pub bell_order: BellOrder,
    pub filter: BTreeSet<FilterValue>,
    pub quiet: Vec<ComputerKey>,
}

/// A `sent.db` that isn't used any more. It lies in the same folder under another name and is never deleted here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PutAside {
    /// Why.
    pub reason: Reason,
    /// Where it is now.
    pub path: PathBuf,
}

/// Why a `sent.db` was put aside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// It can't be read any more, or not all of it.
    Damaged,
    /// It is a good file, but not one of this app.
    Foreign,
    /// Android doesn't have the key any more that its secrets are sealed with. See [`Sent::put_aside_without_key`].
    KeyGone,
    /// The account in it, or the phone's own keys, can't be opened any more, although the key for the secrets is the right
    /// one. See [`Sent::put_aside_without_account`].
    AccountUnreadable,
}

impl Reason {
    const ALL: [Self; 4] = [
        Self::Damaged,
        Self::Foreign,
        Self::KeyGone,
        Self::AccountUnreadable,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Damaged => "damaged",
            Self::Foreign => "foreign",
            Self::KeyGone => "key_gone",
            Self::AccountUnreadable => "account_unreadable",
        }
    }
}

/// Stands in place of a [`Reason`] when the person has signed out. The old file isn't kept then, and nobody is told of it.
const SIGNED_OUT: &str = "signed_out";

/// What there is of the key for the secrets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyState {
    /// There is none yet. Make one with [`Sent::new_key`], have Android wrap it, and give both to [`Sent::keep_key`].
    /// The secrets are [`Locked`](Error::Locked) until then.
    None,
    /// Have Android unwrap this one and give it to [`Sent::unlock`].
    Wrapped(Vec<u8>),
    /// Secrets can be read and written.
    Open,
}

impl Sent {
    /// Opens the file or begins a new one. One that can't be used is put aside.
    pub(crate) fn open(folder: &Arc<Folder>, cache: &Arc<Cache>) -> Result<(Self, Found), Error> {
        folder.finish_replacing(SENT.file, NEXT.file)?;
        let reason = match Self::open_file(folder, cache) {
            Err(NotOpened::Unusable(Unusable::Damaged)) => Reason::Damaged,
            Err(NotOpened::Unusable(Unusable::Foreign)) => Reason::Foreign,
            Err(NotOpened::Error(error)) => return Err(error),
            Ok(opened) => return Ok(opened),
        };
        Self::replace(folder, cache, reason.name(), None, None, (&[], &[]))
    }

    /// Puts the file aside and begins a new one that knows of it.
    ///
    /// The new one is made completely before the old one is touched. When that isn't possible, or the app ends meanwhile,
    /// the old one is where it was, and the next start finds the same state.
    fn replace(
        folder: &Arc<Folder>,
        cache: &Arc<Cache>,
        reason: &str,
        note: Option<&str>,
        bell_order: Option<BellOrder>,
        (key_lists, add_runs): (&[KeyListRow], &[AddRunRow]),
    ) -> Result<(Self, Found), Error> {
        let aside = folder.name_aside(SENT.file)?;
        let made = with_room(cache, || {
            folder.delete(NEXT.file)?;
            let file = folder.open(&NEXT)?;
            file.write(|transaction| {
                Line::create(transaction)?;
                transaction.execute(
                    "INSERT INTO put_aside (id, reason, file) VALUES (1, ?1, ?2)",
                    [reason, &aside],
                )?;
                if let Some(note) = note {
                    let query = "INSERT INTO signed_out (id, note) VALUES (1, ?1)";
                    transaction.execute(query, [note])?;
                }
                if let Some(order) = bell_order {
                    set(transaction, BELL_ORDER, Some(bell_order_name(order)))?;
                }
                for row in key_lists {
                    row.insert(transaction)?;
                }
                for row in add_runs {
                    row.insert(transaction)?;
                }
                Ok(())
            })?;
            Ok(file.shorten()?)
        });
        if let Err(error) = made {
            // Half of one would only take room.
            let _ = folder.delete(NEXT.file);
            return Err(of_a_new_file(error));
        }
        folder.replace(SENT.file, NEXT.file, &aside)?;
        Self::open_file(folder, cache).map_err(of_a_new_file)
    }

    fn open_file(folder: &Arc<Folder>, cache: &Arc<Cache>) -> Result<(Self, Found), NotOpened> {
        let (file, start, line) = with_room(cache, || {
            let file = folder.open(&SENT)?;
            let mut start = file.read(read_everything)?;
            let line = match start.line.take() {
                Some(line) => line,
                None => file.write(Line::create)?,
            };
            if file.read(features::has_old_savings)? {
                file.write(features::drop_old_savings)?;
            }
            Ok::<_, NotOpened>((file, start, line))
        })?;
        let sent = Self {
            file,
            folder: folder.clone(),
            cache: cache.clone(),
            line: Mutex::new((line, Numbers::default())),
            key: RwLock::default(),
            live_departures: Arc::default(),
            departures_owned: Arc::default(),
            waiting: Mutex::default(),
            freed: Mutex::default(),
        };
        let put_aside = match start.put_aside {
            Some((Some(reason), file)) => Some(PutAside {
                reason,
                path: folder.file(&file),
            }),
            Some((None, file)) => {
                // The person is signed out already, so a failure here is no reason to keep them from the app. The next
                // start tries it again.
                let _ = sent.delete_the_old_file(&file);
                None
            }
            None => None,
        };
        let found = Found {
            settings: start.settings,
            membership: start.membership,
            put_aside,
            signed_out: start.signed_out,
        };
        Ok((sent, found))
    }

    /// Finishes [`start_over`](Self::start_over).
    fn delete_the_old_file(&self, name: &str) -> Result<(), Error> {
        // In this order, because the line is all that remembers the file.
        self.folder.delete(name)?;
        self.forget_put_aside()
    }

    /// Changes something in one transaction, together with what waits for one.
    pub(crate) fn write<T>(
        &self,
        change: impl Fn(&Transaction) -> Result<T, Error>,
    ) -> Result<T, Error> {
        with_room(&self.cache, || {
            // Only a write takes something out of the list, and there's one write at a time. So what is written here is still
            // the first part of it when it's done, whatever was added meanwhile.
            let written = std::cell::Cell::new(0);
            self.file.write_then(
                |transaction| {
                    let waiting = lock(&self.waiting).clone();
                    for one in &waiting {
                        one.write(transaction)?;
                    }
                    written.set(waiting.len());
                    change(transaction)
                },
                || drop(lock(&self.waiting).drain(..written.get())),
            )
        })
    }

    /// Writes only the supplied change, even when making room requires a retry.
    pub(crate) fn write_isolated<T>(
        &self,
        change: impl Fn(&Transaction) -> Result<T, Error>,
    ) -> Result<T, Error> {
        with_room(&self.cache, || self.file.write(&change))
    }

    /// What computers know this file's records by. It stays the same as long as the file lives.
    ///
    /// It waits while [`next_number`](Self::next_number) or [`keep_key`](Self::keep_key) writes.
    pub fn identity(&self) -> Identity {
        lock(&self.line).0.identity.clone()
    }

    /// A number that was never given out before and never will be again, also after a crash. Gaps are normal.
    ///
    /// One call in 1,024 writes to the storage, and nobody can say beforehand which one. Until that is done, other calls of
    /// this function wait, and so do [`identity`](Self::identity), [`key_state`](Self::key_state) and
    /// [`unlock`](Self::unlock).
    pub fn next_number(&self, counter: Counter) -> Result<u64, Error> {
        let mut held = lock(&self.line);
        let (line, numbers) = &mut *held;
        if let Some(number) = numbers.next(counter) {
            return Ok(number);
        }
        let more = Numbers::line_for_more(line, counter);
        self.write(|transaction| more.write(transaction))?;
        numbers.take_block(&more, counter);
        *line = more;
        Ok(numbers.next(counter).expect("a new block has numbers"))
    }

    /// The highest number that may have been given out so far. Every later one is higher.
    pub(crate) fn last_number(&self, counter: Counter) -> i64 {
        let held = lock(&self.line);
        held.1.last(&held.0, counter)
    }

    /// Whether the secrets can be opened, and what has to be done if not. Ask this right after opening the store.
    ///
    /// It waits while [`next_number`](Self::next_number) or [`keep_key`](Self::keep_key) writes.
    pub fn key_state(&self) -> KeyState {
        if self.has_open_key() {
            return KeyState::Open;
        }
        match &lock(&self.line).0.key {
            Some(key) => KeyState::Wrapped(key.wrapped.clone()),
            None => KeyState::None,
        }
    }

    /// Takes the key that Android has unwrapped. [`Error::WrongKey`] if the secrets weren't sealed with it.
    ///
    /// When Android fails to unwrap it, try again later and never make a new key. Only when Android says that its own key
    /// doesn't exist, call [`put_aside_without_key`](Self::put_aside_without_key).
    pub fn unlock(&self, key: OpenKey) -> Result<(), Error> {
        let proof = match &lock(&self.line).0.key {
            Some(kept) => kept.proof.clone(),
            None => return Err(Error::WrongKey),
        };
        key.open(&KEY_PROOF, &proof).map_err(|_| Error::WrongKey)?;
        self.set_open_key(key);
        Ok(())
    }

    /// Makes a key for a file that has none. Nothing is sealed with it before [`keep_key`](Self::keep_key).
    pub fn new_key(&self) -> Result<OpenKey, Error> {
        if lock(&self.line).0.key.is_some() {
            return Err(Error::KeyExists);
        }
        OpenKey::random()
    }

    /// Keeps a new key in the form that Android has wrapped it in. From here on secrets can be read and written.
    pub fn keep_key(&self, key: OpenKey, wrapped: &[u8]) -> Result<(), Error> {
        let mut held = lock(&self.line);
        if held.0.key.is_some() {
            return Err(Error::KeyExists);
        }
        let mut line = held.0.clone();
        line.key = Some(WrappedKey {
            wrapped: wrapped.into(),
            proof: key.seal(&KEY_PROOF, b"the right key")?,
        });
        // Only once the wrapped key is on the storage may something be sealed with it. Otherwise it could never be opened
        // again after a crash.
        self.write(|transaction| line.write(transaction))?;
        held.0 = line;
        self.set_open_key(key);
        Ok(())
    }

    /// Begins a new `sent.db`, because Android says that its key for this one doesn't exist any more: the app was copied
    /// to a new phone, or the person has reset the phone's keys. The old file is put aside.
    ///
    /// Never call it because of any other error of Android's. Those pass, and the person would be signed out for nothing.
    ///
    /// After an error of this function the old file is still in use: [`open`](crate::open) the folder again.
    pub fn put_aside_without_key(self) -> Result<(Self, PutAside), Error> {
        self.put_aside(Reason::KeyGone)
    }

    /// The same, because [`LibraryStore::account_opens`](crate::LibraryStore::account_opens) says no. Nobody has decided to sign
    /// out, and nobody knows why it can't be opened. So the old file is kept.
    ///
    /// Going on with it would be worse: the person would sign in again, perhaps to another account, and find the computers
    /// and the words of the old one there.
    pub fn put_aside_without_account(self) -> Result<(Self, PutAside), Error> {
        self.put_aside(Reason::AccountUnreadable)
    }

    fn put_aside(self, reason: Reason) -> Result<(Self, PutAside), Error> {
        let (folder, cache) = (self.folder.clone(), self.cache.clone());
        // They're public and belong to nobody, so what makes the rest of the file useless doesn't concern them.
        let key_lists = self.file.read(KeyListRow::read_for_new_file)?;
        let add_runs = self.file.read(AddRunRow::read_for_new_file)?;
        drop(self);
        let (sent, found) = Self::replace(
            &folder,
            &cache,
            reason.name(),
            None,
            None,
            (&key_lists, &add_runs),
        )?;
        // The new file was made with it a moment ago.
        Ok((sent, found.put_aside.ok_or(Error::Damaged)?))
    }

    /// Signs out: a new, empty `sent.db` takes the place of this one in one step, and this one is deleted. When the app ends
    /// in between, the next opening finishes it.
    ///
    /// The account, pairings, phone's own keys, send log, unsent words and settings go. The order in which the bell lists what
    /// waits, CortexKit's public signing key lists and the count of computer-add runs stay. None belongs to the account.
    /// **The keys and the send log must go together.** Computers know this phone's changes by its key. Asked under a new key
    /// about an old change, a computer would say that it never ran, and it could run twice.
    ///
    /// Before calling this, tell the person what is still open: [`unfinished_commands`](Self::unfinished_commands). Nobody
    /// can find out afterwards what became of them.
    ///
    /// A [`LibraryStore`](crate::LibraryStore) shares this store, so all users of it have to stop first. What it still
    /// wrote would go into the deleted file.
    ///
    /// `note` is what the person has to know at the next sign-in: why they are signed out, and how much of which kind was
    /// still open, for example "2 messages, 1 answer". Every opening gives it back in
    /// [`Opened::signed_out`](crate::Opened::signed_out) until [`forget_signed_out`](Self::forget_signed_out). This store
    /// doesn't look into it. **It must never have a name, a word of the person's or an address in it:** it stands unsealed in
    /// the file of a phone that nobody is signed in to any more, because a new file has no key to seal it with.
    ///
    /// After an error of this function the old file is still in use: [`open`](crate::open) the folder again.
    pub fn start_over(self, note: Option<&str>) -> Result<Self, Error> {
        let (folder, cache) = (self.folder.clone(), self.cache.clone());
        // Nobody has to stay signed in because of a setting that can't be read.
        let bell_order = (self.file.read(read_settings).ok()).map(|its| its.bell_order);
        // A list that is damaged goes along, too: it still says how new it was, and no older one may take its place.
        let key_lists = self.file.read(KeyListRow::read_for_new_file)?;
        let add_runs = self.file.read(AddRunRow::read_for_new_file)?;
        drop(self);
        Ok(Self::replace(
            &folder,
            &cache,
            SIGNED_OUT,
            note,
            bell_order,
            (&key_lists, &add_runs),
        )?
        .0)
    }

    /// Deletes the note of [`start_over`](Self::start_over), once the person has read it.
    pub fn forget_signed_out(&self) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute("DELETE FROM signed_out", [])?;
            Ok(())
        })
    }

    /// Stops telling of the file that was put aside, once **the person has read** that they were signed out and that words
    /// are lost. Until then every opening reports it in [`Opened::put_aside`](crate::Opened::put_aside).
    ///
    /// The file that was put aside stays where it is.
    pub fn forget_put_aside(&self) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute("DELETE FROM put_aside", [])?;
            Ok(())
        })
    }

    /// Writes the settings that the person has changed. Without any, it writes nothing.
    pub fn write_settings(&self, settings: &ForSent) -> Result<(), Error> {
        if settings.is_empty() {
            return Ok(());
        }
        self.write_and_free(|transaction| {
            if let Some((order, chosen)) = &settings.dock {
                write_dock(transaction, order)?;
                set(transaction, CHOSEN, chosen.as_ref().map(FonsoId::as_str))?;
            }
            if let Some(order) = settings.bell_order {
                set(transaction, BELL_ORDER, Some(bell_order_name(order)))?;
            }
            if let Some(filter) = &settings.filter {
                let text = filter_text(filter);
                set(transaction, DOCK_FILTER, text.as_deref())?;
            }
            let freed = words::forget(transaction, &settings.forget, &settings.stays)?;
            owed::forget(transaction, &settings.forget)?;
            vault::forget(transaction, &settings.forget)?;
            records::forget(transaction, &settings.forget)?;
            hires::forget(transaction, &settings.forget)?;
            features::forget(transaction, &settings.forget)?;
            calls::forget(transaction, &settings.forget)?;
            Ok(freed)
        })
    }

    /// The last reading and anchor for the clock used to age local records.
    pub fn age_clock(&self) -> Result<Option<String>, Error> {
        self.file.read(|connection| {
            let query = "SELECT value FROM settings WHERE name = ?1";
            Ok(connection
                .query_row(query, [AGE_CLOCK], |row| row.get(0))
                .optional()?)
        })
    }

    /// Writes the boot count, offset and last reading together.
    pub fn keep_age_clock(&self, value: &str) -> Result<(), Error> {
        self.write(|transaction| set(transaction, AGE_CLOCK, Some(value)))
    }

    /// The device name from the last account list. It goes with everything else when the person signs out.
    pub fn phone_name(&self) -> Result<Option<String>, Error> {
        self.file.read(|connection| {
            let query = "SELECT value FROM settings WHERE name = ?1";
            Ok(connection
                .query_row(query, [PHONE_NAME], |row| row.get(0))
                .optional()?)
        })
    }

    /// Keeps the device name from the account list for the next start.
    pub fn keep_phone_name(&self, name: &str) -> Result<(), Error> {
        self.write(|transaction| set(transaction, PHONE_NAME, Some(name)))
    }

    /// The locally chosen name, separate from the name in the last account list.
    pub fn preferred_phone_name(&self) -> Result<Option<String>, Error> {
        self.file.read(|connection| {
            let query = "SELECT value FROM settings WHERE name = ?1";
            Ok(connection
                .query_row(query, [PREFERRED_PHONE_NAME], |row| row.get(0))
                .optional()?)
        })
    }

    /// Save a local choice before an older account list can arrive.
    pub fn keep_preferred_phone_name(&self, name: &str) -> Result<(), Error> {
        self.write(|transaction| set(transaction, PREFERRED_PHONE_NAME, Some(name)))
    }

    /// The chat levels the person has chosen, including names this version may not know.
    pub fn chat_levels(&self) -> Result<Vec<(String, String)>, Error> {
        self.file.read(|connection| {
            let mut read =
                connection.prepare("SELECT fonso, level FROM chat_levels ORDER BY fonso")?;
            let rows = read.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
            Ok(rows.collect::<rusqlite::Result<_>>()?)
        })
    }

    /// Keeps the choice even if the chat is not currently on a paired computer. All transcripts of works have one choice together, under a name
    /// that no Fonso has.
    pub fn keep_chat_level(&self, fonso: &str, level: &str) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute(
                "INSERT INTO chat_levels (fonso, level) VALUES (?1, ?2) \
                 ON CONFLICT(fonso) DO UPDATE SET level = excluded.level",
                params![fonso, level],
            )?;
            Ok(())
        })
    }

    /// The latest failed turn seen in each chat, by the computer's clock.
    pub fn seen_failures(&self) -> Result<Vec<(String, Millis)>, Error> {
        self.file.read(|connection| {
            let mut read =
                connection.prepare("SELECT fonso, at_ms FROM seen_failures ORDER BY fonso")?;
            let rows = read.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
            Ok(rows.collect::<rusqlite::Result<_>>()?)
        })
    }

    /// An older observation must not bring a newer failure's mark back.
    pub fn keep_seen_failure(&self, fonso: &str, at: Millis) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute(
                "INSERT INTO seen_failures (fonso, at_ms) VALUES (?1, ?2) \
                 ON CONFLICT(fonso) DO UPDATE SET at_ms = max(at_ms, excluded.at_ms)",
                params![fonso, at],
            )?;
            Ok(())
        })
    }

    /// Keeps the digest of a pairing code, and says whether this was the first time. Pair only then.
    pub fn use_code(&self, digest: &[u8; 32], at: Millis) -> Result<bool, Error> {
        self.write(|transaction| {
            let new = transaction.execute(
                "INSERT OR IGNORE INTO used_codes (digest, at) VALUES (?1, ?2)",
                params![digest, at],
            )?;
            Ok(new == 1)
        })
    }

    /// Whether a pairing code was used already.
    pub fn is_code_used(&self, digest: &[u8; 32]) -> Result<bool, Error> {
        self.file.read(|connection| {
            Ok(connection.query_row(
                "SELECT EXISTS (SELECT 1 FROM used_codes WHERE digest = ?1)",
                [digest],
                |row| row.get(0),
            )?)
        })
    }

    /// Brings the file into its short form. Call it when the app has left the front, because a long log makes the next
    /// start slow. It also writes what still waits for a write.
    pub fn shorten(&self) -> Result<(), Error> {
        self.write_waiting()?;
        with_room(&self.cache, || self.file.shorten())
    }

    /// One of SQLite's settings as the open file has it. For tests: a wrong one shows nowhere else.
    #[doc(hidden)]
    pub fn sqlite_setting(&self, name: &str) -> Result<String, Error> {
        self.file.setting(name)
    }

    /// Closes the secrets again, as before [`unlock`](Self::unlock). For tests of what happens when something that has just been
    /// there can't be read or written.
    #[doc(hidden)]
    pub fn lock_again(&self) {
        *self.key.write().unwrap_or_else(PoisonError::into_inner) = None;
    }

    pub(crate) fn with_key<T>(
        &self,
        work: impl FnOnce(&OpenKey) -> Result<T, Error>,
    ) -> Result<T, Error> {
        self.with_optional_key(|key| work(key.ok_or(Error::Locked)?))
    }

    /// Also used when a locked key must not prevent a change that doesn't need secrets.
    pub(crate) fn with_optional_key<T>(&self, work: impl FnOnce(Option<&OpenKey>) -> T) -> T {
        let key = self.key.read().unwrap_or_else(PoisonError::into_inner);
        work(key.as_ref())
    }

    fn has_open_key(&self) -> bool {
        self.with_key(|_| Ok(())).is_ok()
    }

    fn set_open_key(&self, key: OpenKey) {
        *self.key.write().unwrap_or_else(PoisonError::into_inner) = Some(key);
    }
}

impl fmt::Debug for Sent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sent").finish_non_exhaustive()
    }
}

/// A thread that panicked with one of these locks has left nothing half done: they are changed after a commit, in one
/// step.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Does something once more without `cache.db` if the storage is full with it.
fn with_room<T, E: From<Error> + PartialEq>(
    cache: &Cache,
    work: impl Fn() -> Result<T, E>,
) -> Result<T, E> {
    match work() {
        Err(error) if error == Error::Full.into() && cache.give_up().unwrap_or(false) => work(),
        done => done,
    }
}

/// A file that was made a moment ago and can't be used isn't the fault of an old one.
fn of_a_new_file(error: NotOpened) -> Error {
    match error {
        NotOpened::Error(error) => error,
        NotOpened::Unusable(_) => Error::Damaged,
    }
}

/// What is needed at the start.
struct Start {
    settings: Settings,
    line: Option<Line>,
    /// Why the last file was put aside, and its name now. Without a reason it's one that has to be deleted.
    put_aside: Option<(Option<Reason>, String)>,
    signed_out: Option<String>,
    membership: Membership,
}

/// Reads every row of a file of this version, and gives back what is needed at the start.
fn read_everything(connection: &Connection) -> Result<Start, Error> {
    for query in EVERYTHING {
        read_all(connection, query)?;
    }
    Ok(Start {
        settings: read_settings(connection)?,
        line: Line::read(connection)?,
        put_aside: read_put_aside(connection)?,
        signed_out: connection
            .query_row("SELECT note FROM signed_out", [], |row| row.get(0))
            .optional()?,
        membership: read_members(connection)?.0,
    })
}

fn read_put_aside(connection: &Connection) -> Result<Option<(Option<Reason>, String)>, Error> {
    let query = "SELECT reason, file FROM put_aside";
    let kept: Option<(String, String)> = connection
        .query_row(query, [], |row| Ok((row.get(0)?, row.get(1)?)))
        .optional()?;
    let Some((name, file)) = kept else {
        return Ok(None);
    };
    if name == SIGNED_OUT {
        return Ok(Some((None, file)));
    }
    let reason = Reason::ALL.into_iter().find(|reason| reason.name() == name);
    Ok(Some((Some(reason.ok_or(Error::Damaged)?), file)))
}

const CHOSEN: &str = "chosen";
const BELL_ORDER: &str = "bell_order";
/// Only there while something is chosen in it.
const DOCK_FILTER: &str = "dock_filter";
/// Only there after the account has sent the name in a list.
const PHONE_NAME: &str = "phone_name";
const PREFERRED_PHONE_NAME: &str = "preferred_phone_name";
const AGE_CLOCK: &str = "age_clock";

fn bell_order_name(order: BellOrder) -> &'static str {
    match order {
        BellOrder::OldestFirst => "oldest_first",
        BellOrder::NewestFirst => "newest_first",
    }
}

/// `[["workspace","ws-1"],["label","Work"]]`, or `None` for one in which nothing is chosen.
fn filter_text(filter: &BTreeSet<FilterValue>) -> Option<String> {
    let words: Vec<_> = filter.iter().map(FilterValue::as_words).collect();
    (!words.is_empty()).then(|| serde_json::json!(words).to_string())
}

fn read_filter(text: &str) -> Result<BTreeSet<FilterValue>, Error> {
    let words: Vec<(String, String)> = serde_json::from_str(text).map_err(|_| Error::Damaged)?;
    let values = words
        .iter()
        .map(|(kind, which)| FilterValue::from_words(kind, which).ok_or(Error::Damaged));
    values.collect()
}

/// A name or a value that this version doesn't know can only be damage, because a file of a newer version isn't opened.
/// Taking the default instead would change what the person has chosen, and nobody would notice.
fn read_settings(connection: &Connection) -> Result<Settings, Error> {
    let mut settings = Settings::default();
    let mut statement = connection.prepare("SELECT name, value FROM settings")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let (name, value): (String, String) = (row.get(0)?, row.get(1)?);
        match name.as_str() {
            CHOSEN => settings.chosen = Some(value.into()),
            BELL_ORDER => {
                settings.bell_order = [BellOrder::OldestFirst, BellOrder::NewestFirst]
                    .into_iter()
                    .find(|order| bell_order_name(*order) == value)
                    .ok_or(Error::Damaged)?;
            }
            DOCK_FILTER => settings.filter = read_filter(&value)?,
            // Read separately so these names don't have to be sent with the other settings.
            PHONE_NAME | PREFERRED_PHONE_NAME | AGE_CLOCK => {}
            _ => return Err(Error::Damaged),
        }
    }
    let mut statement = connection.prepare("SELECT fonso FROM dock ORDER BY position")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        settings.dock.push(row.get::<_, String>(0)?.into());
    }
    settings.quiet = quiet::read(connection)?;
    Ok(settings)
}

fn set(transaction: &Transaction, name: &str, value: Option<&str>) -> Result<(), Error> {
    match value {
        Some(value) => transaction.execute(
            "REPLACE INTO settings (name, value) VALUES (?1, ?2)",
            [name, value],
        )?,
        None => transaction.execute("DELETE FROM settings WHERE name = ?1", [name])?,
    };
    Ok(())
}

fn write_dock(transaction: &Transaction, order: &[FonsoId]) -> Result<(), Error> {
    transaction.execute("DELETE FROM dock", [])?;
    let mut insert = transaction.prepare("INSERT INTO dock (position, fonso) VALUES (?1, ?2)")?;
    for (position, fonso) in (0_i64..).zip(order) {
        insert.execute(params![position, fonso.as_str()])?;
    }
    Ok(())
}
