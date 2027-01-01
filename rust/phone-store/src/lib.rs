//! What the phone keeps when the app ends. Android ends it at any moment, many times a day on a cheap phone.
//!
//! There are two files for the running app, and one question tells them apart: if it were gone tomorrow, would the person
//! lose anything?
//!
//! - **`sent.db`** ([`Sent`]) holds what the person has written, chosen or sent. A change counts once it is on the storage.
//!   Every version of the app brings the file of the last one along. A damaged file is put aside and never deleted.
//! - **`cache.db`** ([`Cache`]) holds what the computers said last, so that a start shows the pages before any connection
//!   exists. It belongs to one version of the app and is thrown away for any reason.
//!
//! Questions and approvals are in neither.
//!
//! A third one, **`alerts.db`** ([`AlertStore`]), is for the moments in which the app doesn't run and an alert arrives. It
//! lies in another folder and has nothing to do with [`open`].
//!
//! # How it is used
//!
//! 1. [`open`] the folder. That reads both files, so it belongs on a thread that may wait. What comes back is what
//!    [`Views`](phone_views::Views) wants at its start.
//! 2. Look at [`Sent::key_state`]. Settings, drafts and commands work already; the secrets need the key, which only
//!    Android can unwrap.
//! 3. After each input, [`sort`] what its [`Output`](phone_views::Output) wants stored and give the two halves to
//!    [`Sent::write_settings`] and [`Cache::write`], each on a thread of its own.
//!    When a computer was unpaired, first ask [`Sent::words_on`] which words name it, and say with [`ForSent::stays`]
//!    which of them belong to another computer by now.
//! 4. Before a command goes out, [`Sent::start_command`]; when it has ended, [`Sent::end_command`], and
//!    [`Sent::write_waiting`] within a second. A yes that goes to a vault first has [`Sent::keep_vault_answer`] in the place
//!    of the first one, and [`Sent::vault_answers`] gives back at a start what isn't settled. What was signed in the list of the permissions has
//!    [`Sent::keep_signed_records`] and [`Sent::signed_records`] in the same way, and a hire has [`Sent::keep_hire`] and [`Sent::hires`].
//!    A run of a command with "/" begins with [`Sent::start_run`] instead, and at a start [`Sent::kept_runs`] and
//!    [`Sent::sends_of_run`] say what became of it.
//! 5. A photo or a file is copied into a folder of its own, and then [`Sent::add_file`] tells of it. Delete what
//!    [`Sent::freed_files`] names after each write that can end a message or a draft, and at a start what
//!    [`Sent::files_of_nobody`] finds.
//! 6. What another app shares has a number. [`Sent::stage`] tells of each file, and one write of [`Sent::write_outbox`] with
//!    [`OutboxChange::BeginShared`] and [`OutboxChange::IsShared`] sends it to all. At a start, [`Sent::forget_old_shares`].
//! 7. [`Sent::write_speech`] keeps what is known of a recording, and [`Sent::say_into_draft`] puts its words into a field.
//! 8. Before a computer is asked for a call with a Fonso, [`Sent::keep_call_end`]. The line goes with [`Sent::forget_call_end`] when the
//!    computer has taken the end, and [`Sent::call_ends`] says at a start which ends are still owed.
//! 9. When the app has left the front, [`Sent::shorten`] and [`Cache::shorten`].
//!
//! The client library keeps its part of `sent.db` through a [`LibraryStore`].
//!
//! All functions are ordinary ones that wait for the storage. This crate has no thread and no clock. Moments come from the
//! caller, in Unix milliseconds. Only [`LibraryStore`] is given a clock, because the library doesn't tell it the time.
//!
//! # When something goes wrong
//!
//! [`Error::Full`], [`Error::Damaged`] and [`Error::Locked`] are different things for a person: the phone has no room,
//! something is lost, or it's only too early. After any error, nothing of the attempted change is there.

mod alerts;
mod cache;
mod calls;
mod commands;
mod error;
mod features;
mod file;
mod files;
mod hires;
mod identity;
mod library;
mod notes;
mod outbox;
mod owed;
mod quiet;
mod records;
mod reviewed;
mod runs;
mod seal;
mod sent;
mod share;
mod sort;
mod speech;
mod vault;
mod words;

use std::path::Path;
use std::sync::Arc;

use phone_views::{Input, Saved};

pub use alerts::{
    ALERTS_KEPT, AlertStore, Handled, KnownSecret, NamedKey, NamedKeys, NewSecret, NewTicket,
    PhoneKey, Sender, Shown,
};
pub use cache::{
    Cache, CachePart, CacheSizes, CacheStart, CardBytes, KeptCardView, KeptCards, KeptChat,
    KeptGenome, KeptReview,
};
pub use calls::KeptCallEnd;
pub use commands::{Known, NewCommand, Start, Unfinished};
pub use error::Error;
pub use features::{KeptOfFeature, SealedOfFeature};
pub use files::{
    AnswerPhotos, FileChange, FileOwner, KeptFile, QuestionField, SentFile, SharedFile,
};
pub use hires::KeptHire;
pub use identity::{Counter, Identity};
pub use library::{
    AddPin, AddRunOutcome, AddRunStart, AddWrite, Clock, CurrentAdd, DepartureCleanup,
    DepartureOutcome, DepartureOwner, DepartureReservation, DepartureState, DepartureView,
    ExactPairing, ExplicitRemoval, LibraryStore, ListedDeparture, Membership, NoticedAdditions,
    PairingBinding, ProofKey, SavedComputer, SealedAddition, Seals, SeenNotice, SigningKeyStore,
    Standing, TapKey, WatchedAddition, computer_key, public_key,
};
pub use notes::KeptNotes;
pub use outbox::{KeptMessage, OutboxChange, Written};
pub use owed::OwedThing;
pub use records::SignedRecords;
pub use reviewed::LossMark;
pub use runs::{KeptRun, NewRun, RunSends, SendIs};
pub use seal::OpenKey;
pub use sent::{KeyState, PutAside, Reason, Sent};
pub use share::KeptShare;
pub use sort::{ForCache, ForSent, sort};
pub use speech::{KeptSpeech, SpeechChange, ToSay};
pub use vault::{VaultAnswer, VaultCard};
pub use words::{Draft, Field, HalfAnswer, Words, WrittenWords};
pub use zeroize::Zeroizing;

/// The formats of the three files that this version of the app reads and writes, as text: `sent.db`, `cache.db` and
/// `alerts.db`, each with its newest version.
///
/// The library of the app carries it as an exported static, so that a finished package can be asked before it's released:
/// `scripts/release_checks.py` looks for this text in it. An app with an older format than the last released one couldn't
/// open what is on people's phones.
pub const FORMATS: [u8; 54] = {
    let text = *b"alfonso-files: sent.db=000 cache.db=000 alerts.db=000;";
    let text = with_number(text, 23, newest(&sent::SENT));
    let text = with_number(text, 36, newest(&cache::CACHE));
    with_number(text, 50, newest(&alerts::ALERTS))
};

/// The version that a file has after its last step.
const fn newest(shape: &file::Shape) -> u32 {
    shape.migrations[shape.migrations.len() - 1].version
}

/// Writes a number over three digits of a text. A larger one doesn't compile.
const fn with_number(mut text: [u8; 54], at: usize, number: u32) -> [u8; 54] {
    assert!(number < 1000);
    let mut rest = number;
    let mut place = 3;
    while place > 0 {
        place -= 1;
        assert!(text[at + place] == b'0');
        text[at + place] = b'0' + (rest % 10) as u8;
        rest /= 10;
    }
    text
}

/// How a store is opened.
#[derive(Clone, Copy, Debug)]
pub struct Opening<'a> {
    /// The app's own folder for the two files. It's made if it isn't there. Nothing else belongs in it, and it must be left
    /// out of the phone's backup.
    pub folder: &'a Path,
    /// The version of the app. A `cache.db` that another version has made is thrown away.
    pub app_version: &'a str,
    /// Throws `cache.db` away in any case. For a start after the app has failed several times in a row: something in that
    /// file is the most likely cause, and everything in it can be read again.
    pub fresh_cache: bool,
}

/// An open store, with what it has kept.
#[derive(Debug)]
pub struct Opened {
    /// What the person has written, chosen or sent.
    pub sent: Sent,
    /// What the computers said last. `sent` holds it, too, because it deletes it when the phone is full.
    pub cache: Arc<Cache>,
    /// For [`Views`](phone_views::Views) to start with.
    pub saved: Saved,
    /// What the computers said last: one [`Input::Restored`] for each part, and then one [`Input::RestoredBoard`] for each
    /// board. Give it to the views after the paired computers, in this order.
    pub restored: Vec<Input>,
    /// What the Fonsos' pictures are drawn from, without the bytes, the longest unused first. [`Cache::genome`] reads one.
    pub genomes: Vec<KeptGenome>,
    /// The chats that are kept, without their bytes, the longest unused first. [`Cache::chat`] reads one.
    pub chats: Vec<KeptChat>,
    /// The cards that the makers of the tools have drawn, without their bytes. [`Cache::card_bytes`] reads some.
    pub cards: KeptCards,
    /// Set when the last `sent.db` couldn't be used. The person has to hear of it: the app isn't signed in any more, and
    /// words that waited are lost.
    ///
    /// Every opening reports it, until [`Sent::forget_put_aside`] says that the person has read it. When a second file is
    /// put aside before that, only the newer one is reported.
    pub put_aside: Option<PutAside>,
    /// The note that [`Sent::start_over`] has kept, until [`Sent::forget_signed_out`] says that the person has read it.
    pub signed_out: Option<String>,
    /// Whether the phone belongs to an account, and which computers it's paired with. It's there before the key is, so that the
    /// home page needn't wait for Android to open one.
    pub membership: Membership,
    /// What became of the last `cache.db`. It's for the app's own record; a person needn't know.
    pub cache_start: CacheStart,
}

/// Opens both files in a folder, or begins new ones.
///
/// Only one store can have a folder open; another one gets [`Error::InUse`]. The lock is free again when [`Opened::sent`]
/// and [`Opened::cache`] are both dropped, or when the process ends in whatever way.
///
/// `cache.db` never keeps this from succeeding. Every error is about the folder or `sent.db`, and then nothing was put
/// aside.
///
/// It waits for the storage, and a new version of the app may need up to a minute for a large `sent.db`.
pub fn open(opening: Opening<'_>) -> Result<Opened, Error> {
    let folder = Arc::new(file::Folder::lock(opening.folder)?);
    let cache = Arc::new(Cache::new(folder.clone(), opening.app_version));
    let (sent, found) = Sent::open(&folder, &cache)?;
    let (cache_start, kept) = cache.open(opening.fresh_cache);
    Ok(Opened {
        sent,
        cache,
        saved: Saved {
            memory: kept.memory,
            dock: found.settings.dock,
            chosen: found.settings.chosen,
            bell_order: found.settings.bell_order,
            filter: found.settings.filter,
            quiet: found.settings.quiet,
        },
        restored: kept.parts,
        genomes: kept.genomes,
        chats: kept.chats,
        cards: kept.cards,
        put_aside: found.put_aside,
        signed_out: found.signed_out,
        membership: found.membership,
        cache_start,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_formats_of_the_files_are_written_out() {
        let text = std::str::from_utf8(&FORMATS).unwrap();
        let expected = format!(
            "alfonso-files: sent.db={:03} cache.db={:03} alerts.db={:03};",
            newest(&sent::SENT),
            newest(&cache::CACHE),
            newest(&alerts::ALERTS)
        );
        assert_eq!(text, expected);
        let later = with_number(
            *b"alfonso-files: sent.db=000 cache.db=000 alerts.db=000;",
            36,
            120,
        );
        assert_eq!(
            later,
            *b"alfonso-files: sent.db=000 cache.db=120 alerts.db=000;"
        );
    }
}
