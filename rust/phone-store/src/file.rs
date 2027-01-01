//! One folder, its lock, and how a file in it is opened, read and written.

use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use cortexkit_store::{
    DriveCacheFlush, Isolation, Migration, SqliteOpenOptions, SqliteStore, StorageBackend,
    StorageDescriptor, StoreError, StoreLease, acquire_store_lease,
};
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags, OptionalExtension as _, Transaction, TransactionBehavior};

use crate::error::{Error, NotOpened, Refusal, Unusable, is_full, while_checking};

/// The folder with the lock that keeps every other store out of it.
///
/// There's one lock for all files in it. It is held while a damaged file is put aside and a new one begun, so that nobody
/// can come in between. The system gives it back when the process ends in whatever way.
pub(crate) struct Folder {
    path: PathBuf,
    lock: StoreLease,
}

/// What belongs to one of the files whatever is in it.
pub(crate) struct Shape {
    /// The name of the file.
    pub file: &'static str,
    /// The name its versions are recorded under. It also tells the files apart when one lies in the other's place.
    pub versions_of: &'static str,
    /// How each version is made from the one before.
    pub migrations: &'static [Migration],
    /// When a commit counts.
    pub commit: Commit,
    /// Reads every row of a file of this version. A file that has this is looked through before it's used, and it's never
    /// given up without a proof. The others can be thrown away, so nobody has to look.
    pub every_row: Option<Check>,
}

/// Finds out whether something is as it should be.
pub(crate) type Check = fn(&Connection) -> Result<(), Error>;

/// When a commit counts as done.
#[derive(Clone, Copy)]
pub(crate) enum Commit {
    /// When it is on the storage. It survives an empty battery.
    OnStorage,
    /// When the system has it. It survives the end of the app; an empty battery may take the last ones, never a part of
    /// one.
    WithSystem,
}

/// The endings of the files with changes that SQLite keeps beside its own. They belong to it and go wherever it goes: put
/// beside another file of the same name, they would be written into that one. The first is the log. The second is there
/// only while a new file is begun, before it has a log.
const CHANGES: [&str; 2] = ["-wal", "-journal"];
/// Where to find what in the log. SQLite makes it anew.
const INDEX_OF_LOG: &str = "-shm";

/// The name under which `cortexkit-store` records whose a file is.
const OWNER: [&str; 2] = ["alfonso-android", "phone-store"];

impl Folder {
    /// Takes the lock. The folder is made if it isn't there.
    pub fn lock(path: &Path) -> Result<Self, Error> {
        fs::create_dir_all(path)?;
        // One folder has one lock, by whatever way its path is written.
        let path = path.canonicalize()?;
        // The lock is taken for a file that never exists, because it guards the folder and not one file.
        let name = path.join("store");
        let name = name
            .to_str()
            .ok_or_else(|| Error::System("the folder's path isn't UTF-8".into()))?;
        let lock = acquire_store_lease(&StorageDescriptor {
            module_id: OWNER[0].into(),
            storage_namespace: OWNER[1].into(),
            isolation: Isolation::Module,
            backend: StorageBackend::Sqlite { path: name.into() },
        });
        match lock.map_err(Refusal::from) {
            Ok(lock) => Ok(Self { path, lock }),
            Err(refusal) => Err(or_full(&path, refusal.into_error())),
        }
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }

    /// Opens a file, brings it to this version and looks at whether it can be used.
    pub fn open(self: &Arc<Self>, shape: &Shape) -> Result<File, NotOpened> {
        let options = SqliteOpenOptions {
            // Each file has one writer. Two readers are enough for the short questions asked beside it.
            read_pool_size: 2,
            ..Default::default()
        };
        let store = self
            .lock
            .open_scratch(self.file(shape.file), options)
            .map_err(|error| self.look_again(shape, error))?;
        let file = File {
            store,
            folder: self.clone(),
        };
        file.on_writer(|connection| set_commit(connection, shape.commit))?;
        // This is about Apple's computers only, where the app never runs but its tests do. There SQLite would ask the drive
        // for something that Android has no word for and that takes far longer than an `fsync`.
        file.store
            .set_drive_cache_flush(DriveCacheFlush::Off)
            .map_err(|error| Refusal::from(error).into_error())?;
        let version = file.on_writer(|connection| version(connection, shape.versions_of))?;
        if version.is_none() {
            return Err(NotOpened::Unusable(Unusable::Foreign));
        }
        if shape.every_row.is_some() {
            file.on_writer(look_through)?;
            file.on_writer(|connection| has_its_rules(connection, shape, version))?;
        }
        file.on_writer(|connection| can_be_written(connection, &self.file(shape.file)))?;
        let outcome = file
            .store
            .migrate(shape.versions_of, shape.migrations)
            // Never a reason to put the file aside. It was found to be whole a moment ago, so if it isn't the phone, it's
            // a mistake in the step to the new version, and the next version of the app can put that right.
            .map_err(|error| or_full(&self.path, Refusal::from(error).into_error()))
            .map_err(NotOpened::Error)?;
        if outcome.store_ahead() {
            return Err(NotOpened::Error(Error::NewerApp));
        }
        Ok(file)
    }

    /// Begins a new file that only this version of the app will use. An old one must be closed; it's deleted.
    pub fn begin(self: &Arc<Self>, shape: &Shape, app: &str) -> Result<File, Error> {
        self.delete(shape.file)?;
        let begin = || {
            let file = self.open(shape)?;
            file.write(|transaction| {
                transaction.execute("INSERT INTO made_by (app) VALUES (?1)", [app])?;
                Ok(())
            })?;
            Ok(file)
        };
        begin().map_err(|error| {
            // Half of one would only take room.
            let _ = self.delete(shape.file);
            match error {
                NotOpened::Error(error) => error,
                NotOpened::Unusable(_) => Error::Damaged,
            }
        })
    }

    /// Decides what a file is that `cortexkit-store` couldn't open, by looking at it once more without that library.
    ///
    /// Only what is found here is a proof, because only here every error has a code. When the file turns out to be whole,
    /// or can't be looked at now, it stays, and the caller gets the words of the library.
    fn look_again(&self, shape: &Shape, error: StoreError) -> NotOpened {
        let text = match error.into() {
            Refusal::Clear(error) => return NotOpened::Error(or_full(&self.path, error)),
            Refusal::Unclear(text) => text,
        };
        match self.look(shape) {
            Err(NotOpened::Unusable(why)) => NotOpened::Unusable(why),
            Ok(()) | Err(NotOpened::Error(_)) => {
                NotOpened::Error(or_full(&self.path, Error::System(text)))
            }
        }
    }

    /// Looks at everything that makes a file usable. The lock of the folder keeps others out meanwhile.
    fn look(&self, shape: &Shape) -> Result<(), NotOpened> {
        let path = self.file(shape.file);
        // Not only for reading, because SQLite needs to write beside the file to read its log. But it begins no new one.
        let connection = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_WRITE)
            .map_err(Error::from)?;
        (connection.busy_timeout(Duration::from_secs(1))).map_err(Error::from)?;
        look_through(&connection)?;
        if !is_owned_by_us(&connection)? {
            return Err(NotOpened::Unusable(Unusable::Foreign));
        }
        let Some(version) = version(&connection, shape.versions_of)? else {
            return Err(NotOpened::Unusable(Unusable::Foreign));
        };
        can_be_written(&connection, &path)?;
        has_its_rules(&connection, shape, Some(version))?;
        read_every_table(&connection)?;
        // The statements of this version fit only its own files. An older one is whole as far as anybody can say here.
        let ours = shape.migrations.last().map(|last| last.version);
        if let Some(every_row) = shape.every_row
            && Some(version) == ours
        {
            every_row(&connection)?;
        }
        Ok(())
    }

    /// Deletes a file and says whether there was one. Nothing may have it open.
    pub fn delete(&self, name: &str) -> Result<bool, Error> {
        // The file goes first. SQLite throws away changes that it finds without a file, but a file without its changes
        // would be an older one than it was.
        let was_there = remove(&self.file(name))?;
        for ending in CHANGES.into_iter().chain([INDEX_OF_LOG]) {
            remove(&self.file(&format!("{name}{ending}")))?;
        }
        Ok(was_there)
    }

    /// A name under which nothing looks for a file, higher than all that were given before.
    pub fn name_aside(&self, name: &str) -> Result<String, Error> {
        Ok(aside(name, self.last_aside(name)? + 1))
    }

    /// The highest number that a file put aside has, or 0.
    fn last_aside(&self, name: &str) -> Result<u32, Error> {
        let mut last = 0;
        for entry in fs::read_dir(&self.path)? {
            let entry = entry?.file_name();
            let (before, after) = aside_parts(name);
            let number = (entry.to_str())
                .and_then(|entry| entry.strip_prefix(&*before)?.strip_suffix(after))
                .and_then(|number| number.parse().ok());
            last = last.max(number.unwrap_or(0));
        }
        Ok(last)
    }

    /// Gives a file the name that [`name_aside`](Self::name_aside) has said, and puts another one in its place. Nothing may
    /// have either of them open.
    ///
    /// The other one is complete by then. So whenever the app ends in here, [`finish_replacing`](Self::finish_replacing)
    /// can do the rest at the next start.
    pub fn replace(&self, name: &str, by: &str, aside: &str) -> Result<(), Error> {
        for ending in CHANGES {
            // They would be missing after the next step, and nobody would notice.
            let changes = fs::metadata(self.file(&format!("{by}{ending}")));
            if changes.is_ok_and(|changes| changes.len() > 0) {
                return Err(Error::System("the new file isn't complete".into()));
            }
        }
        fs::rename(self.file(name), self.file(aside))?;
        self.finish_replacing(name, by)
    }

    /// Finishes a [`replace`](Self::replace) that the end of the app has cut in two. Otherwise it does nothing, except that
    /// it deletes a new file that never came to its place.
    pub fn finish_replacing(&self, name: &str, by: &str) -> Result<(), Error> {
        if !self.file(by).try_exists()? {
            return Ok(());
        }
        if self.file(name).try_exists()? {
            self.delete(by)?;
            return Ok(());
        }
        // The changes of the old file have to leave first. SQLite would write them into the new one.
        let aside = aside(name, self.last_aside(name)?);
        for ending in CHANGES {
            let changes = self.file(&format!("{name}{ending}"));
            if changes.try_exists()? {
                fs::rename(changes, self.file(&format!("{aside}{ending}")))?;
            }
        }
        remove(&self.file(&format!("{name}{INDEX_OF_LOG}")))?;
        fs::rename(self.file(by), self.file(name))?;
        // Only empty ones are left of the new file.
        self.delete(by)?;
        Ok(())
    }
}

fn aside(name: &str, number: u32) -> String {
    let (before, after) = aside_parts(name);
    format!("{before}{number}{after}")
}

fn aside_parts(name: &str) -> (String, &'static str) {
    let stem = name.strip_suffix(".db").unwrap_or(name);
    (format!("{stem}-aside-"), ".db")
}

fn remove(path: &Path) -> Result<bool, Error> {
    match fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

/// SQLite has several errors for a storage without room, and some of them say only that a write has failed. So the
/// question is asked again with a small file, whose error is clear.
fn or_full(folder: &Path, error: Error) -> Error {
    if !matches!(error, Error::System(_)) {
        return error;
    }
    let path = folder.join("room");
    let tried = fs::File::create(&path).and_then(|mut file| {
        let block = [1; 1024];
        for _ in 0..64 {
            file.write_all(&block)?;
        }
        file.sync_all()
    });
    let _ = fs::remove_file(&path);
    match tried {
        Err(tried) if is_full(&tried) => Error::Full,
        _ => error,
    }
}

/// Sets when a commit counts, and makes sure that it holds. SQLite doesn't refuse a setting that it can't follow; it
/// goes on with another one and says nothing.
fn set_commit(connection: &Connection, commit: Commit) -> Result<(), Error> {
    let level = match commit {
        Commit::OnStorage => 2,
        Commit::WithSystem => 1,
    };
    connection.pragma_update(None, "synchronous", level)?;
    let set: i64 = connection.pragma_query_value(None, "synchronous", |row| row.get(0))?;
    let journal: String = connection.pragma_query_value(None, "journal_mode", |row| row.get(0))?;
    if set == level && journal == "wal" {
        Ok(())
    } else {
        Err(Error::System(format!(
            "SQLite writes with synchronous={set} and journal_mode={journal}"
        )))
    }
}

/// Whether a query finds anything. It is asked of any file, ours or not.
fn finds(connection: &Connection, query: &str) -> Result<bool, Error> {
    (connection.prepare(query))
        .and_then(|mut statement| statement.exists([]))
        .map_err(while_checking)
}

/// Whether the file belongs to this app or to nobody yet.
fn is_owned_by_us(connection: &Connection) -> Result<bool, Error> {
    if !finds(
        connection,
        "SELECT 1 FROM sqlite_schema WHERE name = 'cortexkit_owner'",
    )? {
        return Ok(true);
    }
    let query = "SELECT module_id, storage_namespace FROM cortexkit_owner";
    let owner = connection
        .query_row(query, [], |row| Ok([row.get::<_, String>(0)?, row.get(1)?]))
        .optional()
        .map_err(while_checking)?;
    Ok(owner.is_none_or(|owner| owner == OWNER))
}

/// The version of the file, or 0 for a new one. `None` if it wasn't made by this crate under this name.
fn version(connection: &Connection, versions_of: &str) -> Result<Option<u32>, Error> {
    let has_versions = finds(
        connection,
        "SELECT 1 FROM sqlite_schema WHERE name = 'cortexkit_schema_version'",
    )?;
    let recorded: Option<(u32, u32)> = if has_versions {
        let query = "SELECT max(version), count(*) FROM cortexkit_schema_version
                     WHERE namespace = ?1 HAVING count(*) > 0";
        connection
            .query_row(query, [versions_of], |row| Ok((row.get(0)?, row.get(1)?)))
            .optional()
            .map_err(while_checking)?
    } else {
        None
    };
    match recorded {
        // Each step leaves a line, so a file of version 3 has the lines 1, 2 and 3. A single high number is damage. Taken
        // for a newer version, it would keep the person out forever.
        Some((highest, lines)) if highest == lines => Ok(Some(highest)),
        Some(_) => Err(Error::Damaged),
        None => {
            let others = "SELECT 1 FROM sqlite_schema
                          WHERE name NOT LIKE 'cortexkit%' AND name NOT LIKE 'sqlite%'";
            Ok((!finds(connection, others)?).then_some(0))
        }
    }
}

/// The head of a file can say that it's only for reading. SQLite would tell nobody before the first change.
fn can_be_written(connection: &Connection, path: &Path) -> Result<(), Error> {
    if !connection.is_readonly("main")? {
        Ok(())
    } else if fs::metadata(path)?.permissions().readonly() {
        Err(Error::System("the file may only be read".into()))
    } else {
        Err(Error::Damaged)
    }
}

/// Looks at every page, every row and every rule of the tables. It finds what a broken storage leaves behind, but not a
/// letter that has become another letter: SQLite keeps no check sums.
fn look_through(connection: &Connection) -> Result<(), Error> {
    let found: String = connection
        .query_row("PRAGMA integrity_check(1)", [], |row| row.get(0))
        .map_err(while_checking)?;
    if found == "ok" {
        Ok(())
    } else {
        Err(Error::Damaged)
    }
}

/// Compares the tables' rules with those that this version has written. SQLite keeps them in the file as text, and a letter
/// that has become another one there is found by nobody until a change meets the rule: with `'to_delgte'` in one, no key
/// could be marked for deletion any more, and every later pairing with that computer would fail.
///
/// A step to a new version that changes a table with `ALTER TABLE` also changes this text. Then the text isn't in the
/// statements any more, and every test that opens a file twice says so.
fn has_its_rules(
    connection: &Connection,
    shape: &Shape,
    version: Option<u32>,
) -> Result<(), Error> {
    let ours = shape.migrations.last().map(|last| last.version);
    if version != ours {
        return Ok(());
    }
    let query = "SELECT sql FROM sqlite_schema
                 WHERE sql IS NOT NULL AND name NOT LIKE 'cortexkit%' AND name NOT LIKE 'sqlite%'";
    let mut statement = connection.prepare(query).map_err(while_checking)?;
    let mut rules = statement.query([]).map_err(while_checking)?;
    while let Some(row) = rules.next().map_err(while_checking)? {
        let rule: String = row.get(0).map_err(while_checking)?;
        let is_ours = |step: &Migration| step.statements.contains(&rule);
        if !shape.migrations.iter().any(is_ours) {
            return Err(Error::Damaged);
        }
    }
    Ok(())
}

/// Reads all values of all tables, whatever they are.
fn read_every_table(connection: &Connection) -> Result<(), Error> {
    let query = "SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite%'";
    let mut statement = connection.prepare(query).map_err(while_checking)?;
    let mut names = statement.query([]).map_err(while_checking)?;
    while let Some(row) = names.next().map_err(while_checking)? {
        let name: String = row.get(0)?;
        let name = name.replace('"', "\"\"");
        read_all(connection, &format!("SELECT * FROM \"{name}\""))?;
    }
    Ok(())
}

/// Reads all values that a query gives. Text that isn't text any more is damage that SQLite doesn't look for.
pub(crate) fn read_all(connection: &Connection, query: &str) -> Result<(), Error> {
    let mut statement = connection.prepare(query).map_err(while_checking)?;
    let columns = statement.column_count();
    let mut rows = statement.query([]).map_err(while_checking)?;
    while let Some(row) = rows.next().map_err(while_checking)? {
        for column in 0..columns {
            if let ValueRef::Text(text) = row.get_ref(column)?
                && std::str::from_utf8(text).is_err()
            {
                return Err(Error::Damaged);
            }
        }
    }
    Ok(())
}

/// Which connection of an open file something runs on.
enum Way {
    /// One that only reads, inside a transaction of its own.
    Reader,
    /// The one that can write.
    Writer,
}

fn never_ran() -> ! {
    unreachable!("the store runs what it's given or says why not")
}

/// An open file. Closing it brings its log into it.
pub(crate) struct File {
    store: SqliteStore,
    folder: Arc<Folder>,
}

impl File {
    /// Asks something. It waits for no writer and sees the state of the last commit.
    pub fn read<T>(&self, ask: impl FnOnce(&Connection) -> Result<T, Error>) -> Result<T, Error> {
        self.run(Way::Reader, ask)
    }

    /// The version of the app that has [begun](Folder::begin) the file.
    pub fn made_by(&self) -> Result<String, Error> {
        self.on_writer(|connection| {
            connection
                .query_row("SELECT app FROM made_by", [], |row| row.get(0))
                .map_err(while_checking)
        })
    }

    /// Uses the one connection that can write, outside of a transaction.
    pub fn on_writer<T>(
        &self,
        work: impl FnOnce(&Connection) -> Result<T, Error>,
    ) -> Result<T, Error> {
        self.run(Way::Writer, work)
    }

    /// Changes something in one transaction: all of it or nothing.
    pub fn write<T>(
        &self,
        change: impl FnOnce(&Transaction) -> Result<T, Error>,
    ) -> Result<T, Error> {
        self.write_then(change, || ())
    }

    /// Like [`write`](Self::write), and does something more after the commit, before the next change can begin.
    pub fn write_then<T>(
        &self,
        change: impl FnOnce(&Transaction) -> Result<T, Error>,
        then: impl FnOnce(),
    ) -> Result<T, Error> {
        let (mut change, mut then, mut done) = (Some(change), Some(then), None);
        self.commit(
            &mut |transaction| {
                if let Some(change) = change.take() {
                    done = Some(change(transaction)?);
                }
                Ok(())
            },
            &mut || {
                if let Some(then) = then.take() {
                    then();
                }
            },
        )?;
        Ok(done.unwrap_or_else(|| never_ran()))
    }

    /// The part of [`write_then`](Self::write_then) that is the same for every change. More than a hundred places write or read,
    /// and the compiler would make all of this anew for each. So here, and in [`reach`](Self::reach), nothing depends on a type.
    fn commit(
        &self,
        change: &mut dyn FnMut(&Transaction) -> Result<(), Error>,
        then: &mut dyn FnMut(),
    ) -> Result<(), Error> {
        self.reach(Way::Writer, &mut |connection| {
            // The writer's connection is held for this alone, so there's no other transaction on it.
            let transaction =
                Transaction::new_unchecked(connection, TransactionBehavior::Immediate)?;
            change(&transaction)?;
            transaction.commit()?;
            then();
            Ok(())
        })
    }

    fn run<T>(
        &self,
        way: Way,
        work: impl FnOnce(&Connection) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let (mut work, mut done) = (Some(work), None);
        self.reach(way, &mut |connection| {
            if let Some(work) = work.take() {
                done = Some(work(connection)?);
            }
            Ok(())
        })?;
        Ok(done.unwrap_or_else(|| never_ran()))
    }

    /// `cortexkit-store` turns the errors of SQLite into text. This function carries ours past it, with their meaning.
    fn reach(
        &self,
        way: Way,
        work: &mut dyn FnMut(&Connection) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let mut done = None;
        let run = |connection: &Connection| {
            done = Some(work(connection));
            Ok(())
        };
        let ran = match way {
            Way::Reader => self.store.with_read(run),
            Way::Writer => self.store.with_conn(run),
        };
        let result = match (done, ran) {
            (Some(done), Ok(())) => done,
            (_, Err(error)) => Err(Refusal::from(error).into_error()),
            (None, Ok(())) => never_ran(),
        };
        result.map_err(|error| or_full(&self.folder.path, error))
    }

    /// Brings the log into the file and cuts it to nothing.
    pub fn shorten(&self) -> Result<(), Error> {
        self.on_writer(|connection| {
            connection.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
            Ok(())
        })
    }

    /// What SQLite says about one of its settings on the connection that writes.
    pub fn setting(&self, name: &str) -> Result<String, Error> {
        self.on_writer(|connection| {
            Ok(connection.pragma_query_value(None, name, |row| {
                Ok(match row.get_ref(0)? {
                    ValueRef::Integer(number) => number.to_string(),
                    value => value.as_str().unwrap_or_default().to_owned(),
                })
            })?)
        })
    }
}

/// Errors of the library that it doesn't have today, so they can be planted only here.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::sent::SENT;
    use crate::{Opening, open};

    /// A folder below `target` with a whole `sent.db`.
    fn with_a_whole_file(test: &str) -> Arc<Folder> {
        let program = std::env::current_exe().unwrap();
        let path = program.with_file_name(format!("phone-store-{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        let opening = Opening {
            folder: &path,
            app_version: "1.0",
            fresh_cache: false,
        };
        drop(open(opening).unwrap());
        Arc::new(Folder::lock(&path).unwrap())
    }

    fn after_an_unknown_error(folder: &Folder) -> NotOpened {
        folder.look_again(&SENT, StoreError::Backend("words that nobody knows".into()))
    }

    fn stays() -> NotOpened {
        let text = "storage backend: words that nobody knows";
        NotOpened::Error(Error::System(text.into()))
    }

    #[test]
    fn after_an_unknown_error_a_whole_file_stays() {
        let folder = with_a_whole_file("whole");
        assert_eq!(after_an_unknown_error(&folder), stays());
        // The words don't matter, not even those that SQLite has for a damaged file.
        let malformed = StoreError::Backend("database disk image is malformed".into());
        let NotOpened::Error(Error::System(_)) = folder.look_again(&SENT, malformed) else {
            panic!("a whole file is given up because of a text");
        };
        fs::remove_dir_all(&folder.path).unwrap();
    }

    #[test]
    fn after_an_unknown_error_a_file_that_nobody_can_look_at_stays() {
        let folder = with_a_whole_file("held");
        let other = Connection::open(folder.file(SENT.file)).unwrap();
        other
            .execute_batch("PRAGMA locking_mode = EXCLUSIVE; BEGIN EXCLUSIVE; SELECT * FROM drafts")
            .unwrap();
        assert_eq!(after_an_unknown_error(&folder), stays());
        drop(other);
        fs::remove_file(folder.file(SENT.file)).unwrap();
        assert_eq!(after_an_unknown_error(&folder), stays());
        assert!(!folder.file(SENT.file).exists());
        fs::remove_dir_all(&folder.path).unwrap();
    }

    #[test]
    fn after_an_unknown_error_only_a_file_that_is_proven_bad_is_given_up() {
        let change = |test: &str, sql: &str| {
            let folder = with_a_whole_file(test);
            let connection = Connection::open(folder.file(SENT.file)).unwrap();
            connection.execute_batch(sql).unwrap();
            drop(connection);
            let found = after_an_unknown_error(&folder);
            fs::remove_dir_all(&folder.path).unwrap();
            found
        };
        let damaged = NotOpened::Unusable(Unusable::Damaged);
        let foreign = NotOpened::Unusable(Unusable::Foreign);
        for (test, sql, expected) in [
            ("same", "PRAGMA user_version = 1", stays()),
            ("table", "DROP TABLE drafts", damaged.clone()),
            (
                "again",
                "UPDATE identity SET changes_reserved = 5",
                damaged.clone(),
            ),
            (
                "text",
                "INSERT INTO settings VALUES ('chosen', CAST(x'FF' AS TEXT))",
                damaged.clone(),
            ),
            (
                "version",
                "UPDATE cortexkit_schema_version SET version = version + 1
                 WHERE namespace = 'sent' AND version = (
                     SELECT max(version) FROM cortexkit_schema_version WHERE namespace = 'sent'
                 )",
                damaged,
            ),
            (
                "newer",
                "INSERT INTO cortexkit_schema_version
                 SELECT 'sent', max(version) + 1, 0 FROM cortexkit_schema_version WHERE namespace = 'sent';
                 DROP TABLE drafts",
                stays(),
            ),
            (
                "owner",
                "UPDATE cortexkit_owner SET module_id = 'other'",
                foreign.clone(),
            ),
            (
                "name",
                "UPDATE cortexkit_schema_version SET namespace = 'other'",
                foreign,
            ),
        ] {
            assert_eq!(change(test, sql), expected, "{test}");
        }
        let folder = with_a_whole_file("garbage");
        fs::write(folder.file(SENT.file), "no database").unwrap();
        let found = after_an_unknown_error(&folder);
        assert_eq!(found, NotOpened::Unusable(Unusable::Damaged));
        fs::remove_dir_all(&folder.path).unwrap();
    }
}
