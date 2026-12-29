//! `alerts.db`: what an alert needs when it arrives and the rest of the app isn't running.
//!
//! It lies in a folder of its own with a lock of its own, because an alert can arrive while the store with `sent.db` is
//! open, in this process or in one that is just ending. What is in it are copies and a memory of times, so it's thrown
//! away when it can't be used, and the app fills it again at its next start.
//!
//! **An update of the app brings it along.** Google updates the app by night, and an alert can come before the person has
//! opened the new version. A file that was begun anew then couldn't open it.
//!
//! # When a key of the phone goes
//!
//! A computer goes on sealing with the key of the phone that it knows. So an earlier key stays until
//!
//! 1. each paired computer that takes the key from the phone has taken a newer one, and
//! 2. the account's service has a newer one, which every other computer uses. That is true as soon as a newer one is in this
//!    file: `sent.db` gives a key out only when the service has confirmed it.
//! 3. Both have been true for seven days without a break. So long Google keeps an alert for a phone that is switched off.
//!
//! The keys themselves belong to `sent.db`, and this file only says when one may go: [`AlertStore::phone_keys_over`]. When this
//! file is lost, nobody knows what the computers have taken, and all keys stay until each of them has taken the newest one.
//!
//! # Why the file's own key stays
//!
//! The phone's private keys are copies, and the originals are in `sent.db`. **The secrets of the computers aren't:** they are only here,
//! sealed with the key of this file, and alerts that are under way are sealed with them. With a new key for the file, none of those
//! could be opened any more. So a new key of the phone comes in under the old key of the file, and that costs a question to Android.
//! Only when Android says that the file's key is gone for good, [`AlertStore::put_phone_keys`] gets another one, and throws the secrets away
//! because nobody can open them any more. The next session that may ask for them brings them again.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::Duration;

use cortexkit_store::Migration;
use phone_merge::{ComputerKey, FonsoId, Millis};
use rusqlite::{Connection, OptionalExtension as _, Transaction, params};
use zeroize::Zeroizing;

use crate::error::{Error, NotOpened, while_checking};
use crate::file::{Commit, File, Folder, Shape};
use crate::seal::{OpenKey, Place, fill_with_random};
use crate::sent::lock;

pub(crate) const ALERTS: Shape = Shape {
    file: "alerts.db",
    versions_of: "alerts",
    migrations: &[
        Migration {
            version: 1,
            statements: include_str!("alerts-1.sql"),
        },
        Migration {
            version: 2,
            statements: include_str!("alerts-2.sql"),
        },
        Migration {
            version: 3,
            statements: include_str!("alerts-3.sql"),
        },
    ],
    commit: Commit::WithSystem,
    // Looking through the whole file would take time that an alert doesn't have. Damage shows when a row is read.
    every_row: None,
};

/// How often and how far apart the lock is tried: for two seconds. An old process that is ending needs less, and Android
/// gives a new one little more.
const TRIES: u32 = 80;
const PAUSE: Duration = Duration::from_millis(25);

/// How long the time of an event and a ticket are kept. A message waits seven days at most.
const KEPT: Millis = 30 * 24 * 60 * 60 * 1_000;
// Room ids belong to the account, not to the computer that sent a particular mention.
const ROOM_READ: &str = "";
const END_KEPT: Millis = 10 * 60 * 1_000;

/// How far back the file of the alerts remembers. Whoever wants to compare something with it needn't keep anything older either.
pub const ALERTS_KEPT: Millis = KEPT;

/// How long a key still opens alerts after nobody seals with it any more, because some may be on their way: a key that its
/// computer has stopped naming, and an earlier one of the phone. Google holds an alert so long for a phone that is off.
const KEY_KEPT: Millis = 7 * 24 * 60 * 60 * 1_000;

/// So many earlier secrets of one computer stay at most. A computer that never confirms what it hears would fill the file otherwise.
const EARLIER_SECRETS: i64 = 8;

/// So far a moment can lie before one that was given earlier without the phone having been started meanwhile.
const OVERTAKEN: Millis = 60 * 1_000;

/// `alerts.db`, or the place where it will be.
///
/// The file is opened by the first function that needs it, and stays open. When another process has it, that function
/// waits for up to two seconds and then says [`Error::InUse`]. A second store for the same folder in this process is
/// another one, too: there may be only one.
///
/// When the file is found damaged, a new one takes its place. [`wrapped_key`](Self::wrapped_key) gives `None` then, until
/// the app has put its keys in again.
///
/// A write counts when the system has it. It survives the end of the app.
pub struct AlertStore {
    folder: PathBuf,
    app: String,
    open: Mutex<Option<Open>>,
}

/// The file goes before the lock that guards it.
struct Open {
    file: File,
    folder: Arc<Folder>,
}

/// A key of this phone for alerts: a computer seals with the public half, and the private one opens it.
#[derive(Clone, PartialEq, Eq)]
pub struct PhoneKey {
    /// The public half in small hex digits.
    pub public: String,
    /// The 32 bytes of the private half.
    pub secret: Zeroizing<Vec<u8>>,
}

/// Without the private half.
impl fmt::Debug for PhoneKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PhoneKey({})", self.public)
    }
}

/// A key that a computer signs its alerts with: the short id that names it in an alert, and the whole key.
pub type NamedKey = ([u8; 8], [u8; 32]);

/// The keys that a computer has just named, all of them.
#[derive(Clone, Copy)]
pub struct NamedKeys<'a> {
    /// The computer.
    pub computer: &'a ComputerKey,
    /// The number of the pairing in which it was asked: [`SavedComputer::pairing`](crate::SavedComputer::pairing).
    pub pairing: i64,
    /// What the computer calls itself inside an alert. `None` leaves what is known.
    pub machine: Option<&'a str>,
    /// The keys.
    pub keys: &'a [NamedKey],
    /// Whether the computer takes the phone's own key from the phone. Otherwise it asks the account's service for it.
    pub lists_seal_key: bool,
    /// Now, on a clock that never jumps, goes on while the phone sleeps, and begins anew with each start of the phone. On
    /// Android that is `CLOCK_BOOTTIME`. The time of day won't do: somebody can set it. Take the moment when you make the
    /// call.
    pub steady: Millis,
}

/// The secret that a computer has named for one of its keys.
#[derive(Clone, Copy)]
pub struct NewSecret<'a> {
    /// The short id of the key.
    pub key_id: [u8; 8],
    /// What the computer calls the secret.
    pub id: [u8; 8],
    /// The secret.
    pub secret: &'a Zeroizing<[u8; 32]>,
}

/// A secret that could be opened just now, with the ids that its computer knows. It has no `Debug`.
pub struct KnownSecret {
    /// The short id of the key.
    pub key_id: [u8; 8],
    /// What the computer calls the secret, as it was noted.
    pub id: [u8; 8],
    /// The secret.
    pub secret: Zeroizing<Vec<u8>>,
}

/// A computer that signs its alerts with a certain key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sender {
    /// Which one.
    pub computer: ComputerKey,
    /// What it calls itself inside an alert, if this phone knows it.
    pub machine: Option<String>,
    /// The whole key.
    pub key: [u8; 32],
}

/// What a tap opens, before its notification is shown.
#[derive(Clone, Copy)]
pub struct NewTicket<'a> {
    /// The tag of the notification.
    pub tag: &'a str,
    /// The computer that has sent it, if that is certain.
    pub computer: Option<&'a ComputerKey>,
    /// What sort of thing it's about.
    pub kind: &'a str,
    /// What the tap opens, in the words of the caller.
    pub target: &'a str,
    /// The time of day now.
    pub at: Millis,
    /// Now on the clock of [`NamedKeys::steady`].
    pub arrived: Millis,
}

/// What is known of a notification on the screen: whatever was kept with its ticket.
#[derive(Clone, PartialEq, Eq)]
pub struct Shown {
    /// The ticket itself.
    pub ticket: [u8; 16],
    /// The computer that has sent it, if that was certain.
    pub computer: Option<ComputerKey>,
    /// What sort of thing it's about.
    pub kind: String,
    /// What a tap opens.
    pub target: String,
    /// See [`NewTicket::arrived`].
    pub arrived: Millis,
}

/// What is remembered of an alert once it was handled. All of it is written in one step.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Handled {
    /// The computers that may have sent it. It's more than one only when they share a key and the alert doesn't say which.
    pub computers: Vec<ComputerKey>,
    /// What it's about.
    pub item: String,
    /// When it happened there.
    pub event: Option<Millis>,
    /// The steady clock when a confirmation's end arrived, even when its waiting alert hasn't arrived yet.
    pub confirmation_end: Option<Millis>,
    /// The tag whose earlier tickets are worth nothing any more, because its notification is gone or was replaced.
    pub tag: Option<String>,
    /// The ticket of the notification that is there now.
    pub ticket: Option<[u8; 16]>,
    /// Now.
    pub at: Millis,
}

impl AlertStore {
    /// Says where the file is. It touches nothing yet.
    ///
    /// Nothing else belongs in the folder, and it must be left out of the phone's backup. A file that an earlier version of
    /// the app has made is brought along. `app_version` is only noted in a new one.
    pub fn new(folder: &Path, app_version: &str) -> Self {
        Self {
            folder: folder.into(),
            app: app_version.into(),
            open: Mutex::default(),
        }
    }

    fn lock_folder(&self) -> Result<Arc<Folder>, Error> {
        for _ in 1..TRIES {
            match Folder::lock(&self.folder) {
                Err(Error::InUse) => sleep(PAUSE),
                done => return done.map(Arc::new),
            }
        }
        Folder::lock(&self.folder).map(Arc::new)
    }

    fn open(&self) -> Result<Open, Error> {
        let folder = self.lock_folder()?;
        let file = match self.open_old(&folder)? {
            Some(file) => file,
            None => folder.begin(&ALERTS, &self.app)?,
        };
        Ok(Open { file, folder })
    }

    /// `None` when there is no file that can be used. An error is about the phone. It proves nothing about the file, so that
    /// stays.
    fn open_old(&self, folder: &Arc<Folder>) -> Result<Option<File>, Error> {
        if !folder.file(ALERTS.file).try_exists()? {
            return Ok(None);
        }
        let file = match folder.open(&ALERTS) {
            Ok(file) => file,
            Err(NotOpened::Unusable(_) | NotOpened::Error(Error::NewerApp)) => return Ok(None),
            Err(NotOpened::Error(error)) => return Err(error),
        };
        // Which version has begun it doesn't matter. But a file without that line was never finished.
        let is_whole = (file.made_by()).and_then(|_| file.on_writer(has_all_tables));
        match is_whole {
            Ok(()) => Ok(Some(file)),
            Err(Error::Damaged) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Does something with the file. A damaged one is replaced by a new one on the way.
    fn with<T>(&self, work: impl FnOnce(&File) -> Result<T, Error>) -> Result<T, Error> {
        let mut held = lock(&self.open);
        let open = match &*held {
            Some(open) => open,
            None => held.insert(self.open()?),
        };
        let done = work(&open.file);
        if matches!(done, Err(Error::Damaged))
            && let Some(Open { file, folder }) = held.take()
        {
            drop(file);
            // Without a new one there's none for now, and the next call tries again.
            *held = (folder.begin(&ALERTS, &self.app).ok()).map(|file| Open { file, folder });
        }
        done
    }

    /// Whether the file is open, so that a function needn't wait for its lock.
    pub fn is_open(&self) -> bool {
        lock(&self.open).is_some()
    }

    /// Asks something. The one connection that writes also reads: a second one would have to be opened for each alert that
    /// starts a process.
    fn read<T>(&self, ask: impl FnOnce(&Connection) -> Result<T, Error>) -> Result<T, Error> {
        self.with(|file| file.on_writer(ask))
    }

    /// Changes something, and once more if that has shown that the file is damaged.
    fn write<T>(&self, change: impl Fn(&Transaction) -> Result<T, Error>) -> Result<T, Error> {
        match self.with(|file| file.write(&change)) {
            Err(Error::Damaged) => self.with(|file| file.write(&change)),
            done => done,
        }
    }

    /// A key to seal the phone's keys with, for a file that has none. Have Android wrap it, and give both to
    /// [`put_phone_keys`](Self::put_phone_keys).
    pub fn new_key() -> Result<OpenKey, Error> {
        OpenKey::random()
    }

    /// The key that the phone's keys are sealed with, as Android has wrapped it. `None` in a new file.
    pub fn wrapped_key(&self) -> Result<Option<Vec<u8>>, Error> {
        self.read(|connection| {
            let query = "SELECT wrapped FROM wrapped_key";
            Ok(connection
                .query_row(query, [], |row| row.get(0))
                .optional()?)
        })
    }

    /// Whether exactly the phone's keys with these public halves are there, the first one as the newest, with a key to open
    /// them. It needs no key itself, so that the app can ask at each start.
    pub fn has_phone_keys(&self, public: &[String]) -> Result<bool, Error> {
        let is_wrapped = self.wrapped_key()?.is_some();
        let mut kept: Vec<String> = self.read(|connection| {
            let mut statement = connection.prepare(
                "SELECT public FROM phone_keys JOIN phone_key_order USING (public) ORDER BY number DESC",
            )?;
            let rows = statement.query_map([], |row| row.get(0))?;
            Ok(rows.collect::<Result<_, _>>()?)
        })?;
        let same_newest = kept.first() == public.first();
        // Of the earlier ones only this file knows the order, and it may have learned of several at once.
        let mut public = public.to_vec();
        public.sort_unstable();
        kept.sort_unstable();
        Ok(is_wrapped && same_newest && kept == public)
    }

    /// Puts the phone's private keys for alerts in, the newest first, in place of those that were there. `wrapped` is what
    /// Android has made of `key`. When the same is there already, nothing is written.
    ///
    /// Give all keys that are there, also the earlier ones: one that is missing here is lost. Before the change counts, each
    /// key is read back and opened. So a key that stands in the file could be opened when it came there.
    ///
    /// **With another `wrapped` than before, the secrets of all computers are lost.** Go on with the file's own key as long as Android
    /// opens it. Why, stands at the top of this file.
    pub fn put_phone_keys(
        &self,
        key: &OpenKey,
        wrapped: &[u8],
        keys: &[PhoneKey],
    ) -> Result<(), Error> {
        let same_key = self.wrapped_key()?.is_some_and(|kept| kept == wrapped);
        let names: Vec<String> = keys.iter().map(|its| its.public.clone()).collect();
        let has_all =
            |kept: Vec<Zeroizing<Vec<u8>>>| keys.iter().all(|its| kept.contains(&its.secret));
        if same_key && self.has_phone_keys(&names)? && self.phone_keys(key).is_ok_and(has_all) {
            return Ok(());
        }
        let sealed = (keys.iter())
            .map(|its| Ok((key.seal(&place(&its.public), &its.secret)?, its)))
            .collect::<Result<Vec<_>, Error>>()?;
        self.write(|transaction| {
            if !is_wrapped_as(transaction, wrapped)? {
                transaction.execute("DELETE FROM sender_secrets", [])?;
            }
            transaction.execute("DELETE FROM phone_keys", [])?;
            transaction.execute(
                "REPLACE INTO wrapped_key (id, wrapped) VALUES (1, ?1)",
                [wrapped],
            )?;
            for (sealed, its) in &sealed {
                transaction.execute(
                    "INSERT INTO phone_keys (name, public, sealed) VALUES (?1, ?1, ?2)",
                    params![its.public, sealed],
                )?;
                let query = "SELECT sealed FROM phone_keys WHERE public = ?1";
                let kept: Option<Vec<u8>> = transaction
                    .query_row(query, [&its.public], |row| row.get(0))
                    .optional()?;
                let opened = kept.map(|kept| key.open(&place(&its.public), &kept));
                if opened.transpose()?.as_ref() != Some(&its.secret) {
                    return Err(Error::SealBroken);
                }
            }
            put_in_order(transaction, &names)
        })
    }

    /// The phone's private keys, the newest first. [`Error::SealBroken`] if they weren't sealed with this key.
    pub fn phone_keys(&self, key: &OpenKey) -> Result<Vec<Zeroizing<Vec<u8>>>, Error> {
        let sealed: Vec<(String, Vec<u8>)> = self.read(|connection| {
            let mut statement = connection.prepare(
                "SELECT name, sealed FROM phone_keys LEFT JOIN phone_key_order USING (public)
                 ORDER BY number DESC",
            )?;
            let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
            Ok(rows.collect::<Result<_, _>>()?)
        })?;
        (sealed.iter())
            .map(|(name, sealed)| key.open(&place(name), sealed))
            .collect()
    }

    /// The public half of the phone's newest key, if this file has it with a key to open it. Computers may be told of this one
    /// and of no other.
    pub fn newest_phone_key(&self) -> Result<Option<String>, Error> {
        self.read(|connection| {
            // When the newest one is missing here, an earlier one mustn't take its place.
            let query = "SELECT public FROM phone_key_order JOIN phone_keys USING (public)
                         WHERE number = (SELECT max(number) FROM phone_key_order)
                         AND EXISTS (SELECT 1 FROM wrapped_key)";
            Ok(connection
                .query_row(query, [], |row| row.get(0))
                .optional()?)
        })
    }

    /// A computer has taken this key of the phone and seals with it from now on. Nothing is noted when the pairing is another
    /// one by now.
    pub fn phone_key_was_taken(
        &self,
        computer: &ComputerKey,
        pairing: i64,
        public: &str,
    ) -> Result<(), Error> {
        self.write(|transaction| {
            transaction.execute(
                "UPDATE seal_key_taken SET key = ?3 WHERE computer = ?1 AND pairing = ?2",
                params![computer.as_str(), pairing, public],
            )?;
            Ok(())
        })
    }

    /// The phone's earlier keys that nobody needs any more, by the rule at the top of this file. They stay here until
    /// [`forget_phone_keys`](Self::forget_phone_keys).
    ///
    /// `paired` are all computers that are paired, each with the number of its pairing. One of which this file has heard
    /// nothing may have taken any of the keys, so it keeps all of them until its next session. The others are forgotten here.
    /// `steady` is the moment as in [`NamedKeys::steady`].
    pub fn phone_keys_over(
        &self,
        paired: &[(ComputerKey, i64)],
        steady: Millis,
    ) -> Result<Vec<String>, Error> {
        let keys: i64 = self.read(|connection| {
            let query = "SELECT count(*) FROM phone_key_order";
            Ok(connection.query_row(query, [], |row| row.get(0))?)
        })?;
        if keys < 2 {
            // The newest one never goes, so nearly every start ends here and writes nothing.
            return Ok(Vec::new());
        }
        self.write(|transaction| {
            let mut statement = transaction.prepare("SELECT computer FROM seal_key_taken")?;
            let known = statement.query_map([], |row| row.get(0))?;
            for computer in known.collect::<Result<Vec<String>, _>>()? {
                if paired.iter().all(|(its, _)| its.as_str() != computer) {
                    delete_all_of(transaction, &computer, &["seal_key_taken"])?;
                }
            }
            for (computer, pairing) in paired {
                transaction.execute(
                    "INSERT INTO seal_key_taken (computer, pairing) VALUES (?1, ?2)
                     ON CONFLICT DO UPDATE SET pairing = excluded.pairing, lists = NULL, key = NULL
                     WHERE excluded.pairing > pairing",
                    params![computer.as_str(), pairing],
                )?;
            }
            count_the_time(transaction, steady)?;
            find_what_nobody_uses(transaction)?;
            let query = "SELECT public FROM phone_key_order WHERE over_for >= ?1 ORDER BY number";
            let mut statement = transaction.prepare(query)?;
            let over = statement.query_map([KEY_KEPT], |row| row.get(0))?;
            Ok(over.collect::<Result<_, _>>()?)
        })
    }

    /// Deletes earlier keys of the phone. `sent.db` has to have deleted them already: otherwise the app would find that they
    /// are missing here, and put them in again.
    pub fn forget_phone_keys(&self, public: &[String]) -> Result<(), Error> {
        self.write(|transaction| {
            for public in public {
                for table in ["phone_keys", "phone_key_order"] {
                    let query = format!("DELETE FROM {table} WHERE public = ?1");
                    transaction.execute(&query, [public])?;
                }
            }
            Ok(())
        })
    }

    /// Takes the keys that a computer has named. From now on these count.
    ///
    /// One that it doesn't name any more still opens alerts for seven days, and goes with the first answer of any computer
    /// after that. How long it was, nobody can know for sure: the phone may have been switched off, and the time of day may
    /// have been set. So only the time counts that has surely passed. A key can stay for longer, and never goes too early.
    ///
    /// `false` when the pairing is over or there is a newer one. Then nothing was changed. The first answer in a newer
    /// pairing throws the keys of the older one away at once.
    pub fn put_sender_keys(&self, named: &NamedKeys<'_>) -> Result<bool, Error> {
        self.put_sender_keys_with_name(named, None)
    }

    /// Keep the phone's name for a computer with the keys of that same pairing.
    pub fn put_sender_keys_with_name(
        &self,
        named: &NamedKeys<'_>,
        name: Option<&str>,
    ) -> Result<bool, Error> {
        let computer = named.computer.as_str();
        self.write(|transaction| {
            let query = "SELECT pairing, is_over FROM computers WHERE computer = ?1";
            let known: Option<(i64, bool)> = transaction
                .query_row(query, [computer], |row| Ok((row.get(0)?, row.get(1)?)))
                .optional()?;
            let is_same = match known {
                Some((newest, is_over)) if named.pairing == newest => {
                    if is_over {
                        return Ok(false);
                    }
                    true
                }
                Some((newest, _)) if named.pairing < newest => return Ok(false),
                _ => false,
            };
            if !is_same {
                let tables = ["computers", "sender_keys", "seal_key_taken"];
                delete_all_of(transaction, computer, &tables)?;
            }
            transaction.execute(
                "INSERT INTO computers (computer, machine, pairing, is_over, name) VALUES (?1, ?2, ?3, 0, ?4)
                 ON CONFLICT DO UPDATE SET machine = coalesce(excluded.machine, machine), name = coalesce(excluded.name, name)",
                params![computer, named.machine, named.pairing, name],
            )?;
            transaction.execute("DELETE FROM removed_senders WHERE computer = ?1", [computer])?;
            count_the_time(transaction, named.steady)?;
            // Whoever has once taken a key from the phone goes on counting by it, see `alerts-1.sql`.
            transaction.execute(
                "INSERT INTO seal_key_taken (computer, pairing, lists) VALUES (?1, ?2, ?3)
                 ON CONFLICT DO UPDATE SET lists = CASE WHEN excluded.lists = 1 THEN 1
                                                        WHEN lists IN (1, 2) THEN 2
                                                        ELSE 0 END
                 WHERE pairing = excluded.pairing",
                params![computer, named.pairing, named.lists_seal_key],
            )?;
            find_what_nobody_uses(transaction)?;
            transaction.execute(
                "UPDATE sender_keys SET unnamed_for = 0 WHERE computer = ?1 AND unnamed_for IS NULL",
                [computer],
            )?;
            for (id, key) in named.keys {
                // Not with `REPLACE`: that deletes the line first, and the secrets of the key would go with it.
                transaction.execute(
                    "INSERT INTO sender_keys (computer, key, key_id, unnamed_for) VALUES (?1, ?2, ?3, NULL)
                     ON CONFLICT DO UPDATE SET unnamed_for = NULL",
                    params![computer, key, id],
                )?;
                transaction.execute("DELETE FROM removed_senders WHERE key_id = ?1", [id])?;
            }
            Ok(true)
        })
    }

    /// Bring the names up to date without reviving an old pairing or introducing a sender's keys.
    pub fn rename_senders(
        &self,
        names: &[(ComputerKey, i64, Option<String>)],
    ) -> Result<(), Error> {
        self.write(|transaction| {
            let query = "UPDATE computers SET name = ?3 WHERE computer = ?1 AND pairing = ?2 AND is_over = 0 AND name IS NOT ?3";
            let mut statement = transaction.prepare_cached(query)?;
            for (computer, pairing, name) in names {
                statement.execute(params![computer.as_str(), pairing, name])?;
            }
            Ok(())
        })
    }

    /// The phone's own name of a sender after its signing key has been checked.
    pub fn computer_name(&self, computer: &ComputerKey) -> Result<Option<String>, Error> {
        self.read(|connection| {
            let query = "SELECT name FROM computers WHERE computer = ?1 AND is_over = 0";
            Ok(connection
                .query_row(query, [computer.as_str()], |row| {
                    row.get::<_, Option<String>>(0)
                })
                .optional()?
                .flatten())
        })
    }

    /// The keys of a computer that count, as they are in the file now. Those that it has stopped
    /// naming aren't among them. There are none when this isn't its pairing any more.
    pub fn sender_keys(
        &self,
        computer: &ComputerKey,
        pairing: i64,
    ) -> Result<Vec<NamedKey>, Error> {
        self.read(|connection| {
            let query = "SELECT key_id, key FROM sender_keys JOIN computers USING (computer)
                         WHERE computer = ?1 AND pairing = ?2 AND unnamed_for IS NULL ORDER BY key_id";
            let mut statement = connection.prepare(query)?;
            let rows = statement.query_map(params![computer.as_str(), pairing], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// Takes the secrets that a computer has named. One for a key that it doesn't name itself is passed over. A key without one here
    /// keeps what it has. An earlier secret of the same key stays for alerts that are on their way.
    ///
    /// `wrapped` is `key` as Android has wrapped it, and it has to be the file's own. [`Error::SealBroken`] otherwise, and when one can't
    /// be read back. Then nothing was changed. Nothing is changed either when the pairing is over or there is a newer one.
    pub fn put_secrets(
        &self,
        key: &OpenKey,
        wrapped: &[u8],
        computer: &ComputerKey,
        pairing: i64,
        secrets: &[NewSecret<'_>],
    ) -> Result<(), Error> {
        let computer = computer.as_str();
        self.write(|transaction| {
            if !is_wrapped_as(transaction, wrapped)? {
                return Err(Error::SealBroken);
            }
            for new in secrets {
                let query = "SELECT key FROM sender_keys JOIN computers USING (computer)
                             WHERE computer = ?1 AND pairing = ?2 AND is_over = 0
                             AND key_id = ?3 AND unnamed_for IS NULL";
                let its: Option<[u8; 32]> = transaction
                    .query_row(query, params![computer, pairing, new.key_id], |row| {
                        row.get(0)
                    })
                    .optional()?;
                if let Some(its) = its {
                    put_secret(transaction, key, computer, &its, new)?;
                }
            }
            transaction.execute(
                &format!(
                    "DELETE FROM sender_secrets WHERE computer = ?1 AND number IN (
                         SELECT number FROM sender_secrets AS its WHERE computer = ?1 AND NOT {COUNTS}
                         ORDER BY number DESC LIMIT -1 OFFSET {EARLIER_SECRETS})"
                ),
                [computer],
            )?;
            Ok(())
        })
    }

    /// Whether there is a secret for one of the keys that this computer names. It needs no key.
    pub fn has_secrets(&self, computer: &ComputerKey, pairing: i64) -> Result<bool, Error> {
        self.read(|connection| {
            let query = "SELECT EXISTS (
                             SELECT 1 FROM sender_secrets JOIN sender_keys USING (computer, key)
                             JOIN computers USING (computer)
                             WHERE computer = ?1 AND pairing = ?2 AND unnamed_for IS NULL)";
            let params = params![computer.as_str(), pairing];
            Ok(connection.query_row(query, params, |row| row.get(0))?)
        })
    }

    /// The secret that counts for each key that this computer names, opened just now. **One that can't be opened isn't among them:** a
    /// computer that is told of it would seal alerts that nobody can read.
    pub fn named_secrets(
        &self,
        key: &OpenKey,
        computer: &ComputerKey,
        pairing: i64,
    ) -> Result<Vec<KnownSecret>, Error> {
        /// The computer's key, its short id, the id of the secret, and the secret as it's sealed in the file.
        type Row = ([u8; 32], [u8; 8], [u8; 8], Vec<u8>);
        let found: Vec<Row> = self.read(|connection| {
            let query = format!(
                "SELECT its.key, key_id, secret_id, sealed FROM sender_secrets AS its
                 JOIN sender_keys USING (computer, key) JOIN computers USING (computer)
                 WHERE computer = ?1 AND pairing = ?2 AND unnamed_for IS NULL AND {COUNTS}
                 ORDER BY key_id"
            );
            let mut statement = connection.prepare(&query)?;
            let rows = statement.query_map(params![computer.as_str(), pairing], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })?;
        let known = found
            .into_iter()
            .filter_map(|(sender, key_id, id, sealed)| {
                let place = place_of_secret(computer.as_str(), &sender, &id);
                let secret = key.open(&secret_place(&place), &sealed).ok()?;
                Some(KnownSecret { key_id, id, secret })
            });
        Ok(known.collect())
    }

    /// Everything with which an alert can be sealed that this computer has signed with this key: the secret that counts first, and then the
    /// earlier ones. One that can't be opened is left out.
    pub fn secrets_of(
        &self,
        key: &OpenKey,
        computer: &ComputerKey,
        sender: &[u8; 32],
    ) -> Result<Vec<Zeroizing<Vec<u8>>>, Error> {
        let sealed: Vec<([u8; 8], Vec<u8>)> = self.read(|connection| {
            let query = "SELECT secret_id, sealed FROM sender_secrets
                         WHERE computer = ?1 AND key = ?2 ORDER BY number DESC";
            let mut statement = connection.prepare(query)?;
            let rows = statement.query_map(params![computer.as_str(), sender], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })?;
        let opened = sealed.into_iter().filter_map(|(id, sealed)| {
            let place = place_of_secret(computer.as_str(), sender, &id);
            key.open(&secret_place(&place), &sealed).ok()
        });
        Ok(opened.collect())
    }

    /// A computer has surely taken an acknowledgement that names these secrets and no others. So it seals with none of its earlier ones
    /// any more, and their time begins. Nothing is noted when the pairing is another one by now.
    pub fn secrets_were_taken(
        &self,
        computer: &ComputerKey,
        pairing: i64,
        ids: &[[u8; 8]],
        steady: Millis,
    ) -> Result<(), Error> {
        let computer = computer.as_str();
        let earlier: Vec<([u8; 32], [u8; 8])> = self.read(|connection| {
            let query = format!(
                "SELECT its.key, secret_id FROM sender_secrets AS its JOIN computers USING (computer)
                 WHERE computer = ?1 AND pairing = ?2 AND over_for IS NULL AND NOT {COUNTS}"
            );
            let mut statement = connection.prepare(&query)?;
            let rows = statement
                .query_map(params![computer, pairing], |row| Ok((row.get(0)?, row.get(1)?)))?;
            Ok(rows.collect::<Result<_, _>>()?)
        })?;
        let over: Vec<_> = (earlier.iter())
            .filter(|(_, id)| !ids.contains(id))
            .collect();
        if over.is_empty() {
            // Nearly every acknowledgement ends here and writes nothing.
            return Ok(());
        }
        self.write(|transaction| {
            // What begins now begins at the moment up to which was counted.
            count_the_time(transaction, steady)?;
            for (key, id) in &over {
                transaction.execute(
                    "UPDATE sender_secrets SET over_for = 0
                     WHERE computer = ?1 AND key = ?2 AND secret_id = ?3 AND over_for IS NULL",
                    params![computer, key, id],
                )?;
            }
            Ok(())
        })
    }

    /// Whether this computer takes the phone's own key from the phone, as it has said last in this pairing.
    pub fn lists_seal_key(&self, computer: &ComputerKey, pairing: i64) -> Result<bool, Error> {
        self.read(|connection| {
            let query = "SELECT EXISTS (SELECT 1 FROM seal_key_taken
                         WHERE computer = ?1 AND pairing = ?2 AND lists = 1)";
            let params = params![computer.as_str(), pairing];
            Ok(connection.query_row(query, params, |row| row.get(0))?)
        })
    }

    /// The computers that this file has heard of, each with the number of its newest pairing and whether that is over.
    pub fn pairings(&self) -> Result<Vec<(ComputerKey, i64, bool)>, Error> {
        self.read(|connection| {
            let query = "SELECT computer, pairing, is_over FROM computers ORDER BY computer";
            let mut statement = connection.prepare(query)?;
            let rows = statement.query_map([], |row| {
                Ok((row.get::<_, String>(0)?.into(), row.get(1)?, row.get(2)?))
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// All computers that have a key with this short id.
    pub fn senders(&self, key_id: [u8; 8]) -> Result<Vec<Sender>, Error> {
        self.read(|connection| {
            let query =
                "SELECT computer, machine, key FROM sender_keys JOIN computers USING (computer)
                         WHERE key_id = ?1 ORDER BY computer";
            let mut statement = connection.prepare(query)?;
            let rows = statement.query_map([key_id], |row| {
                Ok(Sender {
                    computer: row.get::<_, String>(0)?.into(),
                    machine: row.get(1)?,
                    key: row.get(2)?,
                })
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// Whether each of these computers still has a key here. [`forget`](Self::forget) takes the keys of a computer away together with
    /// everything else that is known about it.
    pub fn have_keys(&self, computers: &[ComputerKey]) -> Result<bool, Error> {
        self.read(|connection| {
            let query = "SELECT EXISTS (SELECT 1 FROM sender_keys WHERE computer = ?1)";
            for computer in computers {
                if !connection.query_row(query, [computer.as_str()], |row| row.get(0))? {
                    return Ok(false);
                }
            }
            Ok(true)
        })
    }

    /// The time of the newest event of an item that is known for any of these computers.
    pub fn newest(&self, computers: &[ComputerKey], item: &str) -> Result<Option<Millis>, Error> {
        self.read(|connection| {
            let query = "SELECT event FROM newest WHERE computer = ?1 AND item = ?2";
            let mut newest = None;
            for computer in computers {
                let event = connection
                    .query_row(query, [computer.as_str(), item], |row| row.get(0))
                    .optional()?;
                newest = newest.max(event);
            }
            Ok(newest)
        })
    }

    /// How far this phone already knows the person has read a room.
    pub fn room_read(&self, room: &str) -> Result<Option<u64>, Error> {
        self.read(|connection| {
            let query = "SELECT event FROM newest WHERE computer = ?1 AND item = ?2";
            let through: Option<i64> = connection
                .query_row(query, [ROOM_READ, room], |row| row.get(0))
                .optional()?;
            Ok(through.map(|through| (through as u64) ^ (1 << 63)))
        })
    }

    /// Remembers the furthest read position, even if an older list or a delayed page arrives next.
    pub fn keep_rooms_read<'a>(
        &self,
        read: impl IntoIterator<Item = (&'a str, u64)> + Clone,
    ) -> Result<(), Error> {
        self.write(|transaction| {
            let mut upsert = transaction.prepare_cached(
                "INSERT INTO newest (computer, item, event, seen) VALUES (?1, ?2, ?3, 0)
                 ON CONFLICT DO UPDATE SET event = excluded.event WHERE excluded.event > event",
            )?;
            for (room, through) in read.clone() {
                // Flip the high bit so SQLite's signed integer order preserves the full sequence-number order.
                upsert.execute(params![ROOM_READ, room, (through ^ (1 << 63)) as i64])?;
            }
            Ok(())
        })
    }

    /// Whether a confirmation ended in the last ten minutes of this boot.
    pub fn confirmation_ended(
        &self,
        computer: &ComputerKey,
        item: &str,
        steady: Millis,
    ) -> Result<bool, Error> {
        self.read(|connection| {
            let query = "SELECT ended_at FROM confirmations WHERE computer = ?1 AND item = ?2";
            let ended: Option<Millis> = connection
                .query_row(query, [computer.as_str(), item], |row| row.get(0))
                .optional()?;
            Ok(ended.is_some_and(|then| then <= steady && steady.saturating_sub(then) < END_KEPT))
        })
    }

    /// Remembers what was done with an alert, and forgets what is older than 30 days.
    pub fn remember(&self, handled: &Handled) -> Result<(), Error> {
        self.write(|transaction| {
            for computer in &handled.computers {
                let computer = computer.as_str();
                if let Some(event) = handled.event {
                    transaction.execute(
                        "INSERT INTO newest (computer, item, event, seen) VALUES (?1, ?2, ?3, ?4)
                         ON CONFLICT DO UPDATE SET event = max(event, excluded.event), seen = excluded.seen",
                        params![computer, handled.item, event, handled.at],
                    )?;
                }
                if let Some(ended_at) = handled.confirmation_end {
                    transaction.execute(
                        "DELETE FROM confirmations WHERE ended_at <= ?1 OR ended_at > ?2",
                        params![ended_at.saturating_sub(END_KEPT), ended_at],
                    )?;
                    transaction.execute(
                        "INSERT INTO confirmations (computer, item, ended_at) VALUES (?1, ?2, ?3)
                         ON CONFLICT DO UPDATE SET ended_at = excluded.ended_at",
                        params![computer, handled.item, ended_at],
                    )?;
                }
            }
            if let Some(tag) = &handled.tag {
                transaction.execute(
                    "DELETE FROM tickets WHERE tag = ?1 AND ticket IS NOT ?2",
                    params![tag, handled.ticket],
                )?;
            }
            let too_old = handled.at.saturating_sub(KEPT);
            transaction.execute("DELETE FROM newest WHERE computer <> ?1 AND seen < ?2", params![ROOM_READ, too_old])?;
            for (table, moment) in [
                ("tickets", "at"),
                ("to_take_away", "at"),
            ] {
                let query = format!("DELETE FROM {table} WHERE {moment} < ?1");
                transaction.execute(&query, [too_old])?;
            }
            Ok(())
        })
    }

    /// Keeps what a tap opens, under a random number that nobody can guess.
    pub fn new_ticket(&self, new: &NewTicket<'_>) -> Result<[u8; 16], Error> {
        let mut ticket = [0; 16];
        fill_with_random(&mut ticket)?;
        let computer = new.computer.map(ComputerKey::as_str);
        self.write(|transaction| {
            // This notification takes the place of the old one.
            transaction.execute("DELETE FROM to_take_away WHERE tag = ?1", [new.tag])?;
            transaction.execute(
                "INSERT INTO tickets (ticket, tag, computer, kind, target, at, arrived)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    ticket,
                    new.tag,
                    computer,
                    new.kind,
                    new.target,
                    new.at,
                    new.arrived
                ],
            )?;
            Ok(())
        })?;
        Ok(ticket)
    }

    /// What is known of the notification with this tag, as far as its ticket still tells.
    pub fn shown(&self, tag: &str) -> Result<Option<Shown>, Error> {
        self.read(|connection| {
            let query = "SELECT ticket, computer, kind, target, arrived FROM tickets
                         WHERE tag = ?1 ORDER BY number DESC LIMIT 1";
            let shown = connection.query_row(query, [tag], |row| {
                Ok(Shown {
                    ticket: row.get(0)?,
                    computer: row.get::<_, Option<String>>(1)?.map(ComputerKey::from),
                    kind: row.get(2)?,
                    target: row.get(3)?,
                    arrived: row.get(4)?,
                })
            });
            Ok(shown.optional()?)
        })
    }

    /// The notifications whose tap opens this, each tag with its newest ticket and with [`NewTicket::arrived`]. A tag whose newest
    /// ticket opens something else isn't among them.
    pub fn shown_for(&self, target: &str) -> Result<Vec<(String, [u8; 16], Millis)>, Error> {
        self.read(|connection| {
            // Of all lines in a group, SQLite takes the other columns from the one with the highest number.
            let query = "SELECT tag, ticket, arrived FROM (
                             SELECT tag, ticket, arrived, target, max(number) FROM tickets GROUP BY tag)
                         WHERE target = ?1 ORDER BY tag";
            let mut statement = connection.prepare(query)?;
            let rows = statement.query_map([target], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// All notifications of which something is known, each tag with its newest ticket and what a tap on it opens.
    pub fn all_shown(&self) -> Result<Vec<(String, [u8; 16], String)>, Error> {
        self.read(|connection| {
            // Of all lines in a group, SQLite takes the other columns from the one with the highest number.
            let query =
                "SELECT tag, ticket, target, max(number) FROM tickets GROUP BY tag ORDER BY tag";
            let mut statement = connection.prepare(query)?;
            let rows =
                statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// Notes the files of finished pictures, one for each of these Fonsos, and forgets those files that are gone. The files that are
    /// named have to be there already.
    pub fn put_faces(&self, faces: &[(FonsoId, String)], gone: &[String]) -> Result<(), Error> {
        self.write(|transaction| {
            for file in gone {
                transaction.execute("DELETE FROM faces WHERE file = ?1", [file])?;
            }
            for (fonso, file) in faces {
                transaction.execute(
                    "INSERT INTO faces (fonso, file) VALUES (?1, ?2)
                     ON CONFLICT DO UPDATE SET file = excluded.file WHERE file IS NOT excluded.file",
                    [fonso.as_str(), file],
                )?;
            }
            Ok(())
        })
    }

    /// The file with the finished picture of this Fonso, as far as anybody has noted one.
    pub fn face(&self, fonso: &FonsoId) -> Result<Option<String>, Error> {
        self.read(|connection| {
            let query = "SELECT file FROM faces WHERE fonso = ?1";
            Ok(connection
                .query_row(query, [fonso.as_str()], |row| row.get(0))
                .optional()?)
        })
    }

    /// Gives what a tap opens without using up the ticket.
    pub fn ticket_target(&self, ticket: [u8; 16]) -> Result<Option<String>, Error> {
        self.read(|connection| {
            let query = "SELECT target FROM tickets WHERE ticket = ?1";
            Ok(connection
                .query_row(query, [ticket], |row| row.get(0))
                .optional()?)
        })
    }

    /// Forgets a ticket once its page has opened. It may already be gone.
    pub fn was_opened(&self, ticket: [u8; 16]) -> Result<(), Error> {
        match self.write(|transaction| {
            transaction.execute("DELETE FROM tickets WHERE ticket = ?1", [ticket])?;
            Ok(())
        }) {
            // The navigator remembers opening this page even if the storage can't delete its ticket.
            Err(Error::Full) => Ok(()),
            result => result,
        }
    }

    /// Forgets everything about a computer whose pairing with this number is over, and gives back its notifications that may
    /// still be there: each tag with its newest ticket.
    ///
    /// The number stays, so that nothing that was asked for in that pairing gets in any more. When there is a newer pairing
    /// already, nothing is changed. The names of the notifications stay, too, see [`to_take_away`](Self::to_take_away).
    pub fn forget(
        &self,
        computer: &ComputerKey,
        pairing: i64,
    ) -> Result<Vec<(String, [u8; 16])>, Error> {
        let computer = computer.as_str();
        self.write(|transaction| {
            let query = "SELECT pairing FROM computers WHERE computer = ?1";
            let newest: Option<i64> = transaction
                .query_row(query, [computer], |row| row.get(0))
                .optional()?;
            if newest.is_some_and(|newest| pairing < newest) {
                return Ok(Vec::new());
            }
            // Of all lines in a group, SQLite takes the other columns from the one with the highest number.
            let query =
                "SELECT tag, ticket, max(number) FROM tickets WHERE computer = ?1 GROUP BY tag";
            let mut statement = transaction.prepare(query)?;
            let shown = statement.query_map([computer], |row| Ok((row.get(0)?, row.get(1)?)))?;
            let shown = shown.collect::<Result<_, _>>()?;
            // A restored computer can share the key. It still needs its alerts while it is paired.
            transaction.execute(
                "INSERT OR IGNORE INTO removed_senders (key_id, computer)
                 SELECT DISTINCT own.key_id, own.computer FROM sender_keys AS own
                 WHERE own.computer = ?1 AND NOT EXISTS (
                     SELECT 1 FROM sender_keys AS other JOIN computers USING (computer)
                     WHERE other.key_id = own.key_id AND other.computer <> own.computer AND is_over = 0
                 ) ORDER BY own.key_id",
                [computer],
            )?;
            transaction.execute(
                "DELETE FROM removed_senders WHERE number IN (
                     SELECT number FROM removed_senders ORDER BY number DESC LIMIT -1 OFFSET 200
                 )",
                [],
            )?;
            let tables = [
                "computers",
                "sender_keys",
                "seal_key_taken",
                "newest",
                "confirmations",
                "tickets",
            ];
            transaction.execute(
                "REPLACE INTO to_take_away (tag, ticket, at)
                 SELECT tag, ticket, at FROM (
                     SELECT tag, ticket, at, max(number) FROM tickets WHERE computer = ?1 GROUP BY tag)",
                [computer],
            )?;
            delete_all_of(transaction, computer, &tables)?;
            transaction.execute(
                "INSERT INTO computers (computer, machine, pairing, is_over) VALUES (?1, NULL, ?2, 1)",
                params![computer, pairing],
            )?;
            Ok(shown)
        })
    }

    /// The ID can be read even when the phone's own keys are still locked.
    pub fn sender_was_removed(&self, id: [u8; 8]) -> Result<bool, Error> {
        self.read(|connection| {
            Ok(connection.query_row(
                "SELECT EXISTS (SELECT 1 FROM removed_senders WHERE key_id = ?1)",
                [id],
                |row| row.get(0),
            )?)
        })
    }

    /// A computer can send in its new pairing before the phone has read its keys again.
    pub fn clear_removed_senders(&self, paired: &[(ComputerKey, i64)]) -> Result<(), Error> {
        self.write(|transaction| {
            for (computer, pairing) in paired {
                transaction.execute(
                    "DELETE FROM removed_senders WHERE computer = ?1 AND EXISTS (
                         SELECT 1 FROM computers WHERE computer = ?1 AND pairing < ?2
                     )",
                    params![computer.as_str(), pairing],
                )?;
            }
            Ok(())
        })
    }

    /// The notifications of forgotten computers, each tag with its ticket. Some may have left the screen long ago. They are named
    /// here until they are as old as everything else that this file throws away, or until another one has the tag.
    pub fn to_take_away(&self) -> Result<Vec<(String, [u8; 16])>, Error> {
        self.read(|connection| {
            let mut statement =
                connection.prepare("SELECT tag, ticket FROM to_take_away ORDER BY tag")?;
            let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
            Ok(rows.collect::<Result<_, _>>()?)
        })
    }

    /// Deletes the file, whatever is in it.
    ///
    /// Besides signing out, this has to follow **whenever `sent.db` is a new file:** the pairings are numbered from 1 again
    /// then, and to a file that remembers higher numbers every answer would look late for good.
    pub fn delete(&self) -> Result<(), Error> {
        let mut held = lock(&self.open);
        let folder = match held.take() {
            Some(Open { file, folder }) => {
                drop(file);
                folder
            }
            None => self.lock_folder()?,
        };
        folder.delete(ALERTS.file)?;
        Ok(())
    }

    /// One of SQLite's settings as the open file has it. For tests: a wrong one shows nowhere else.
    #[doc(hidden)]
    pub fn sqlite_setting(&self, name: &str) -> Result<String, Error> {
        self.with(|file| file.setting(name))
    }
}

/// Without the target and the ticket, which stands for it: a log must not have them.
impl fmt::Debug for Shown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Shown")
            .field("computer", &self.computer)
            .field("kind", &self.kind)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for AlertStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AlertStore").finish_non_exhaustive()
    }
}

/// Reads every column of every table but `made_by`, which is read whenever a file is opened.
const EVERY_COLUMN: [&str; 14] = [
    "SELECT wrapped FROM wrapped_key",
    "SELECT name, public, sealed FROM phone_keys",
    "SELECT computer, machine, pairing, is_over, name FROM computers",
    "SELECT computer, key, key_id, unnamed_for FROM sender_keys",
    "SELECT number, key_id, computer FROM removed_senders",
    "SELECT until FROM counted",
    "SELECT computer, item, event, seen FROM newest",
    "SELECT computer, item, ended_at FROM confirmations",
    "SELECT number, ticket, tag, computer, kind, target, at, arrived FROM tickets",
    "SELECT tag, ticket, at FROM to_take_away",
    "SELECT public, number, over_for FROM phone_key_order",
    "SELECT computer, pairing, lists, key FROM seal_key_taken",
    "SELECT computer, key, secret_id, number, sealed, over_for FROM sender_secrets",
    "SELECT fonso, file FROM faces",
];

/// Finds out whether the description of the tables is whole, without reading a row. A missing table would look like a
/// mistake in a statement later, and the file would never be replaced.
fn has_all_tables(connection: &Connection) -> Result<(), Error> {
    for query in EVERY_COLUMN {
        connection.prepare(query).map_err(while_checking)?;
    }
    Ok(())
}

fn delete_all_of(transaction: &Transaction, computer: &str, tables: &[&str]) -> Result<(), Error> {
    for table in tables {
        let query = format!("DELETE FROM {table} WHERE computer = ?1");
        transaction.execute(&query, [computer])?;
    }
    Ok(())
}

/// Notes which keys the phone has, the newest first. Those that the file knows already keep their places and their times.
fn put_in_order(transaction: &Transaction, public: &[String]) -> Result<(), Error> {
    let mut statement = transaction.prepare("SELECT public, number FROM phone_key_order")?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    let mut known: Vec<(String, i64)> = rows.collect::<Result<_, _>>()?;
    known.retain(|(its, _)| public.contains(its));
    transaction.execute(
        "DELETE FROM phone_key_order WHERE public NOT IN (SELECT public FROM phone_keys)",
        [],
    )?;
    let number_of = |known: &[(String, i64)], public: &String| {
        let its = known.iter().find(|(its, _)| its == public);
        its.map(|(_, number)| *number)
    };
    let Some((newest, earlier)) = public.split_first() else {
        return Ok(());
    };
    // Of an earlier key that this file has never heard of, nobody knows when it was made. It counts as the oldest. That does no
    // harm: no computer that this file knows can have taken it, and the others keep all keys.
    for public in earlier {
        if number_of(&known, public).is_none() {
            let least = known.iter().map(|(_, number)| *number).min();
            let number = least.unwrap_or(0) - 1;
            place_in_order(transaction, public, number)?;
            known.push((public.clone(), number));
        }
    }
    let others = known.iter().filter(|(its, _)| its != newest);
    let highest = others.map(|(_, number)| *number).max();
    let own = number_of(&known, newest);
    if own.is_none_or(|own| highest.is_some_and(|highest| highest > own)) {
        place_in_order(transaction, newest, highest.unwrap_or(0) + 1)?;
    }
    Ok(())
}

fn place_in_order(transaction: &Transaction, public: &str, number: i64) -> Result<(), Error> {
    transaction.execute(
        "REPLACE INTO phone_key_order (public, number, over_for) VALUES (?1, ?2, NULL)",
        params![public, number],
    )?;
    Ok(())
}

/// Begins to count for each earlier key of the phone that nobody seals with any more, and stops for each with which somebody may
/// again. To be called right after [`count_the_time`]: what begins here begins at the moment up to which was counted.
fn find_what_nobody_uses(transaction: &Transaction) -> Result<(), Error> {
    // A computer uses the key that it has taken, whatever it says of itself by now. One that never takes any asks the service, which
    // has the newest one. Of one that this file hasn't heard from, nobody knows what it has taken.
    transaction.execute(
        "UPDATE phone_key_order SET over_for = CASE
             WHEN number = (SELECT max(number) FROM phone_key_order) THEN NULL
             WHEN EXISTS (
                 SELECT 1 FROM seal_key_taken
                 LEFT JOIN phone_key_order AS taken ON taken.public = seal_key_taken.key
                 WHERE lists IS NOT 0
                 AND coalesce(taken.number <= phone_key_order.number, 1)
             ) THEN NULL
             ELSE coalesce(over_for, 0)
         END",
        [],
    )?;
    Ok(())
}

/// Counts for how long each key hasn't been used, and deletes those of computers for which that is long enough. The phone's own
/// have to go from `sent.db` first.
///
/// The clock is one that begins anew when the phone starts, and nobody notes when that happens. All the same, what is
/// counted here never is more than what has passed. If the phone hasn't started since the last time, the difference is
/// exact. If it has, then all the time on the clock has passed since, and the difference is less than that.
fn count_the_time(transaction: &Transaction, now: Millis) -> Result<(), Error> {
    let until: Option<Millis> = transaction
        .query_row("SELECT until FROM counted", [], |row| row.get(0))
        .optional()?;
    let passed = match until {
        Some(until) if now >= until => now.saturating_sub(until),
        // Two calls that have overtaken each other look like a start of the phone, and all the time on its clock would be
        // counted by mistake. Counting nothing is safe in both cases.
        Some(until) if until.saturating_sub(now) < OVERTAKEN => return Ok(()),
        // The clock has begun anew, so all that it shows has passed since.
        Some(_) => now.max(0),
        // Nothing was counted yet, so there is nothing to count for.
        None => 0,
    };
    for (table, time) in [
        ("sender_keys", "unnamed_for"),
        ("phone_key_order", "over_for"),
        ("sender_secrets", "over_for"),
    ] {
        // More than enough stays enough. Without a limit, the sum could become too large for its column.
        let query =
            format!("UPDATE {table} SET {time} = min({time} + ?1, ?2) WHERE {time} IS NOT NULL");
        transaction.execute(&query, [passed.min(KEY_KEPT), KEY_KEPT])?;
    }
    transaction.execute(
        "DELETE FROM sender_keys WHERE unnamed_for >= ?1",
        [KEY_KEPT],
    )?;
    transaction.execute(
        "DELETE FROM sender_secrets WHERE over_for >= ?1",
        [KEY_KEPT],
    )?;
    transaction.execute(
        "REPLACE INTO counted (id, until) VALUES (1, ?1)",
        [now.max(0)],
    )?;
    Ok(())
}

/// Whether a line of `sender_secrets AS its` has the secret that counts for its key.
const COUNTS: &str = "(its.number = (SELECT max(number) FROM sender_secrets AS other
                                     WHERE other.computer = its.computer AND other.key = its.key))";

/// Whether the key of this file is the one that Android has wrapped like this.
fn is_wrapped_as(transaction: &Transaction, wrapped: &[u8]) -> Result<bool, Error> {
    let kept: Option<Vec<u8>> = transaction
        .query_row("SELECT wrapped FROM wrapped_key", [], |row| row.get(0))
        .optional()?;
    Ok(kept.is_some_and(|kept| kept == wrapped))
}

/// Makes this the secret that counts for its key, unless it is already and can be opened.
fn put_secret(
    transaction: &Transaction,
    key: &OpenKey,
    computer: &str,
    sender: &[u8; 32],
    new: &NewSecret<'_>,
) -> Result<(), Error> {
    let place = place_of_secret(computer, sender, &new.id);
    let is_it = |sealed: &[u8]| {
        let opened = key.open(&secret_place(&place), sealed);
        opened.is_ok_and(|opened| opened[..] == new.secret[..])
    };
    let query = "SELECT secret_id, sealed FROM sender_secrets WHERE computer = ?1 AND key = ?2
                 ORDER BY number DESC LIMIT 1";
    let newest: Option<([u8; 8], Vec<u8>)> = transaction
        .query_row(query, params![computer, sender], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .optional()?;
    if newest.is_some_and(|(id, sealed)| id == new.id && is_it(&sealed)) {
        return Ok(());
    }
    // One number for all keys of a computer, so that the oldest of all can be found.
    let query = "SELECT coalesce(max(number), 0) + 1 FROM sender_secrets WHERE computer = ?1";
    let number: i64 = transaction.query_row(query, [computer], |row| row.get(0))?;
    transaction.execute(
        "REPLACE INTO sender_secrets (computer, key, secret_id, number, sealed, over_for)
         VALUES (?1, ?2, ?3, ?4, ?5, NULL)",
        params![
            computer,
            sender,
            new.id,
            number,
            key.seal(&secret_place(&place), &new.secret[..])?
        ],
    )?;
    let query = "SELECT sealed FROM sender_secrets
                 WHERE computer = ?1 AND key = ?2 AND secret_id = ?3 AND number = ?4";
    let kept: Option<Vec<u8>> = transaction
        .query_row(query, params![computer, sender, new.id, number], |row| {
            row.get(0)
        })
        .optional()?;
    match kept.is_some_and(|kept| is_it(&kept)) {
        true => Ok(()),
        false => Err(Error::SealBroken),
    }
}

/// The row of a secret, for its seal: a secret that somebody has moved to another computer or key isn't opened there. The two ids at the
/// end have a fixed length, so no two rows have the same text.
fn place_of_secret(computer: &str, sender: &[u8; 32], id: &[u8; 8]) -> String {
    let hex = |bytes: &[u8]| -> String { bytes.iter().map(|byte| format!("{byte:02x}")).collect() };
    format!("{computer}/{}/{}", hex(sender), hex(id))
}

fn secret_place(row: &str) -> Place<'_> {
    Place {
        table: "sender_secrets",
        column: "sealed",
        row,
    }
}

/// Where a private key of the phone stands.
fn place(name: &str) -> Place<'_> {
    Place {
        table: "phone_keys",
        column: "sealed",
        row: name,
    }
}
