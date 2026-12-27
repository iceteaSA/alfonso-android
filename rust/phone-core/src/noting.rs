//! What a [`Note`] is in the record that the person can read and share, in words that say what has happened without the code.
//!
//! Some notes hold more than may stand there: the text of a reason, the id of a key, the page of a Fonso. Those parts are left out here,
//! and what comes as a code of a computer passes only if it is one, see [`Line::code`]. Android's own log still gets the whole note.

use phone_approval::Note as CardNote;
use phone_call::Note as CallNote;
use phone_link::Thing;
use phone_record::{Computer, Line};
use phone_store::{CacheStart, Error, PutAside, Reason};
use phone_views::{ComputerKey, Part, UnreadKind};

use crate::alerts::AlertsNote;
use crate::driver::NotTaken;
use crate::joining::WhySignedOut;
use crate::kotlin::{Note, SigningNote, View};
use crate::permissions::PermissionsNote;

pub(crate) fn words(note: &Note) -> Line {
    match note {
        Note::Cache(start) => Line::new(match start {
            CacheStart::Kept => "what the computers said last is still here",
            CacheStart::First => "nothing was kept yet of what the computers say",
            CacheStart::Asked => {
                "what the computers said last is thrown away, after several failed starts"
            }
            CacheStart::OtherVersion => {
                "what the computers said last is from another version of the app and is thrown away"
            }
            CacheStart::Damaged => {
                "what the computers said last couldn't be read any more and is thrown away"
            }
        }),
        Note::PutAside(PutAside { reason, .. }) => {
            Line::new("the file with the sign-in couldn't be used any more:").and(match reason {
                Reason::Damaged => "it's damaged",
                Reason::Foreign => "it isn't one of this app",
                Reason::KeyGone => "Android doesn't have its key any more",
                Reason::AccountUnreadable => "the account in it can't be opened",
            })
        }
        Note::Store(error) => of_error(Line::new("the storage has refused something:"), error),
        Note::AccountUnreadable(seals) => {
            Line::new("the account can't be opened although the key is right.")
                .and("Of the other secrets, whole:")
                .number(seals.whole)
                .then(", broken:")
                .number(seals.broken)
        }
        Note::SignsOut(why) => Line::new(match why {
            WhySignedOut::ByThePerson => "the phone leaves the account, as the person wants",
            WhySignedOut::StillListed => {
                "the phone leaves the account, and may still be on its list"
            }
            WhySignedOut::DeviceRemoved => "the phone was removed from the account",
            WhySignedOut::AccountDeleted => "the account was deleted",
        }),
        Note::Unreadable {
            computer,
            part,
            kind,
            ..
        } => unreadable(computer, *kind).and(match part {
            Part::Names => "about the names of its Fonsos",
            Part::Places => "about where the Fonsos are",
            Part::Fleet => "about what its Fonsos do",
            Part::Questions => "about its questions",
            Part::Approvals => "about its approvals",
            Part::Rooms => "about its rooms",
        }),
        Note::UnreadableBoard { computer, kind, .. } => {
            unreadable(computer, *kind).and("about the board of a Fonso")
        }
        Note::UnreadableHistory { computer, .. } => {
            unreadable(computer, UnreadKind::Answer).and("about the history of a Fonso")
        }
        Note::UnreadableRoom { computer, kind, .. } => {
            unreadable(computer, *kind).and("about a room")
        }
        Note::WatchEnded(computer, thing, end) => {
            about(computer, "it says no longer by itself what is new")
                .and(match thing {
                    Thing::Questions => "about its questions:",
                    Thing::Approvals => "about its approvals:",
                    Thing::Fleet => "about what its Fonsos do:",
                    Thing::Names => "about the names of its Fonsos:",
                    Thing::Places => "about where the Fonsos are:",
                    Thing::OwnProof => "about whether it trusts this app:",
                    Thing::SenderKeys => "about its keys for alerts:",
                    Thing::Board(_) | Thing::NextBoard(_) => "about the board of a Fonso:",
                    Thing::Details(_) => "about the history of a Fonso:",
                    Thing::Room(_) => "about a room:",
                    Thing::Permissions => "about what may be done without asking:",
                    Thing::Rooms => "about its rooms:",
                })
                .code(&format!("{end:?}"))
        }
        Note::Malformed(_) => Line::new("a command of the app's own screens couldn't be read"),
        Note::UnknownCode {
            service,
            operation,
            code,
        } => Line::new("a computer has refused")
            .and(service)
            .and(operation)
            .and("with a code that this version doesn't know:")
            .code(code),
        Note::Signing(note) => signing(note),
        Note::UnknownInCard(names) => {
            Line::new("the open approval has parts that this version doesn't know:")
                .number(names.len())
        }
        Note::Again(view) => {
            Line::new("a screen has lost a page and gets it once more:").and(page(view))
        }
        Note::AccountRefuses => {
            Line::new("the account's service has refused a call about new devices")
        }
        Note::Alerts(note) => alerts(note),
        Note::PresenceRefused(computer, code) => {
            about(computer, "it doesn't want to hear where the person is:").code(code)
        }
        Note::Call(note) => Line::new(match note {
            CallNote::Unreadable => "a call: a message of Google's couldn't be read",
            CallNote::AnotherInteraction => "a call: a message of Google's was about another call",
            CallNote::GoogleError => "a call: Google has said an error",
            CallNote::CostLeftOut => {
                "a call: what Google has said about the cost couldn't be passed on"
            }
            CallNote::NoWayToAnswer => {
                "a call: Google's voice has asked something that nobody can answer"
            }
            CallNote::SayWithoutId => {
                "a call: the computer wants something said without a number for it"
            }
        }),
        Note::Feature(feature, line) => Line::new("the page").and(feature).and("notes:").code(line),
        Note::Permissions(computer, note) => permissions(computer, note),
        Note::CannotBeDrawn { version, .. } => {
            Line::new("a picture of a Fonso can't be drawn. Its kind has the version")
                .number(*version)
        }
        Note::PictureNotWritten(_) => Line::new("a finished picture couldn't be written"),
        Note::DrawsAmongTheOthers(_) => {
            Line::new("Android didn't put the drawing of pictures behind everything else")
        }
    }
}

fn about(computer: &ComputerKey, words: &'static str) -> Line {
    Line::new(words).about(Computer::of(computer.as_str()))
}

fn unreadable(computer: &ComputerKey, kind: UnreadKind) -> Line {
    about(
        computer,
        match kind {
            UnreadKind::Answer => "this version can't read its answer",
            UnreadKind::Notice => "this version can't read its notice",
        },
    )
}

/// The system's own text for an error is left out, because it can name a file.
fn of_error(line: Line, error: &Error) -> Line {
    line.and(match error {
        Error::InUse => "another run of the app still has it",
        Error::Full => "the phone is full",
        Error::Damaged => "a file is damaged",
        Error::NewerApp => "it was written by a newer version of the app",
        Error::Locked => "the secrets aren't open yet",
        Error::WrongKey => "the key is another one",
        Error::KeyExists => "there is a key already",
        Error::SealBroken => "a secret can't be opened",
        Error::OldEdition => "the words in the field were newer",
        Error::System(_) => "the system says no",
    })
}

fn signing(note: &SigningNote) -> Line {
    match note {
        SigningNote::Page(CardNote::CannotBeWritten) => {
            Line::new("what an approval wants signed doesn't fit into its form")
        }
        SigningNote::Page(CardNote::WrongSignature(why)) => {
            Line::new("a signature of this phone doesn't fit:").code(&format!("{why:?}"))
        }
        SigningNote::KeyRefused {
            computer,
            by_the_vault,
            code,
            ..
        } => about(
            computer,
            match by_the_vault {
                true => "its vault doesn't take this phone's key for approvals:",
                false => "it doesn't take this phone's key for approvals:",
            },
        )
        .code(code),
        SigningNote::SecondKeyRefused { computer, code, .. } => about(
            computer,
            "it doesn't take this phone's key for approvals by a tap:",
        )
        .code(code),
        SigningNote::VaultRefused(code) => Line::new("a vault has refused a yes:").code(code),
        SigningNote::VaultUnsure(None) => {
            Line::new("nobody knows whether a vault has allowed something. It has said nothing")
        }
        SigningNote::VaultUnsure(Some(code)) => {
            Line::new("nobody knows whether a vault has allowed something. It has said last:")
                .code(code)
        }
        SigningNote::CardRefused(code) => {
            Line::new("a vault has allowed something, and the computer doesn't take it:").code(code)
        }
    }
}

fn alerts(note: &AlertsNote) -> Line {
    use phone_alerts::KeysRefused;
    match note {
        AlertsNote::File(error) => of_error(
            Line::new("the file for alerts has refused something:"),
            error,
        ),
        AlertsNote::NotWrapped => Line::new("Android hasn't kept the key of the file for alerts"),
        AlertsNote::NotOpened => Line::new("Android hasn't opened the key of the file for alerts"),
        AlertsNote::SecretsRefused(computer, code) => {
            about(computer, "its vault doesn't give the secrets for alerts:").code(code)
        }
        AlertsNote::SecretsUnreadable(computer, _) => about(
            computer,
            "the answer of its vault about the secrets for alerts can't be read",
        ),
        AlertsNote::KeysNotNamed(computer, why) => {
            about(computer, "it doesn't name its keys for alerts:").code(&format!("{why:?}"))
        }
        AlertsNote::KeysUnreadable(computer, _) => about(
            computer,
            "its answer about its keys for alerts can't be read",
        ),
        AlertsNote::NotTaken(computer, why) => {
            let line = about(computer, "its keys for alerts weren't taken:");
            match why {
                KeysRefused::NoKeys => line.and("there are none in the answer"),
                KeysRefused::NotAKey => line.and("one of them isn't a key"),
                KeysRefused::OldPairing => line.and("it was paired anew meanwhile"),
                KeysRefused::File(error) => of_error(line, error),
            }
        }
        AlertsNote::SealsWith(computer, id) => about(
            computer,
            match id {
                Some(_) => "it has said with which key of this phone it seals its alerts",
                None => "it hasn't said with which key of this phone it seals its alerts",
            },
        ),
        AlertsNote::Refused(computer, code) => about(
            computer,
            "it doesn't take the word that its keys for alerts are here:",
        )
        .code(code),
        AlertsNote::AddressNotTaken(why) => {
            let line = Line::new("the account's service hasn't taken where alerts can be sent:");
            match why {
                NotTaken::NoWayToGoogle => line.and("it has no access to Google"),
                NotTaken::NotAnAddress => line.and("it doesn't take it for an address"),
                NotTaken::NoKey => line.and("the phone has no key for alerts"),
                NotTaken::Other(status) => line.and("the answer was").number(*status),
            }
        }
    }
}

fn permissions(computer: &ComputerKey, note: &PermissionsNote) -> Line {
    let line = |words, code: &str| about(computer, words).code(code);
    match note {
        PermissionsNote::Unreadable(_) => about(
            computer,
            "its list of what may be done without asking can't be read",
        ),
        PermissionsNote::AnswerUnreadable(_) => about(
            computer,
            "its answer about ending a permission can't be read",
        ),
        PermissionsNote::NotShown(code) => {
            line("it doesn't show what may be done without asking:", code)
        }
        PermissionsNote::NotPrepared(code) => {
            line("it hasn't prepared a permission for a signature:", code)
        }
        PermissionsNote::NotPublished(code) => line("it hasn't taken a signed permission:", code),
        PermissionsNote::NotRevoked(code) => line("it hasn't ended a permission:", code),
    }
}

/// Without whose page it is.
fn page(view: &View) -> &'static str {
    match view {
        View::App => "the app itself",
        View::Home => "the Fonsos",
        View::Filter => "the filter of the dock",
        View::Bell => "the bell",
        View::Rooms => "the rooms",
        View::Room(_) => "a room",
        View::Fonso(_) => "a Fonso",
        View::Details(_) => "the history of a Fonso",
        View::Question => "a question",
        View::Approval => "an approval",
        View::Notes => "the notes on a document",
        View::Version => "an earlier version of a document",
        View::Document => "a document",
        View::Account => "the devices of the account",
        View::Chat => "a chat",
        View::Commands => "the commands in a chat",
        View::Step => "a step in a chat",
        View::Search => "the search in a chat",
        View::Permissions => "what may be done without asking",
        View::Share { .. } => "the sheet for sharing",
        View::Fields => "the fields",
        View::Calls => "the calls",
        View::Shortcuts => "the Fonsos in Android's sheet",
        View::Record => "the record",
        View::Storage => "what is kept on the phone",
        View::Feature(name) => name,
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use phone_alerts::KeysRefused;
    use phone_link::{FonsoNumber, RoomNumber, WatchEnd};
    use phone_record::{Moment, Recorder};
    use phone_store::Seals;

    use super::*;

    /// What must not be in the record, wherever a text comes from outside.
    const PRIVATE: [&str; 8] = [
        "Ada Lovelace",
        "studio",
        "ada-macbook",
        "somebody@example.test",
        "192.0.2.7:9444",
        "fe80::1c2:3ff",
        "/srv/ada/plans.md",
        "4f1dd9a0c2b7e6554f1dd9a0c2b7e6554f1dd9a0c2b7e6554f1dd9a0c2b7e655",
    ];

    /// Every note there is, with this text in each place that takes one.
    fn notes(text: &str) -> Vec<Note> {
        let key = || ComputerKey::from(text);
        let word = || text.to_owned();
        let mut notes = Vec::new();
        for start in [
            CacheStart::Kept,
            CacheStart::First,
            CacheStart::Asked,
            CacheStart::OtherVersion,
            CacheStart::Damaged,
        ] {
            notes.push(Note::Cache(start));
        }
        for reason in [
            Reason::Damaged,
            Reason::Foreign,
            Reason::KeyGone,
            Reason::AccountUnreadable,
        ] {
            let path = Path::new(text).into();
            notes.push(Note::PutAside(PutAside { reason, path }));
        }
        for error in [Error::Full, Error::System(word())] {
            notes.push(Note::Store(error.clone()));
            notes.push(Note::Alerts(AlertsNote::File(error.clone())));
            let refused = KeysRefused::File(error);
            notes.push(Note::Alerts(AlertsNote::NotTaken(key(), refused)));
        }
        notes.push(Note::AccountUnreadable(Seals {
            whole: 3,
            broken: 1,
        }));
        for why in [
            WhySignedOut::ByThePerson,
            WhySignedOut::StillListed,
            WhySignedOut::DeviceRemoved,
            WhySignedOut::AccountDeleted,
        ] {
            notes.push(Note::SignsOut(why));
        }
        for kind in [UnreadKind::Answer, UnreadKind::Notice] {
            for part in Part::ALL {
                notes.push(Note::Unreadable {
                    computer: key(),
                    part,
                    kind,
                    reason: word(),
                });
            }
            notes.push(Note::UnreadableBoard {
                computer: key(),
                kind,
                reason: word(),
            });
            notes.push(Note::UnreadableRoom {
                computer: key(),
                kind,
                reason: word(),
            });
        }
        notes.push(Note::UnreadableHistory {
            computer: key(),
            reason: word(),
        });
        for thing in [
            Thing::Questions,
            Thing::Board(FonsoNumber(7)),
            Thing::Room(RoomNumber(7)),
        ] {
            notes.push(Note::WatchEnded(key(), thing, WatchEnd::TooLarge));
        }
        notes.push(Note::Malformed(7));
        notes.push(Note::UnknownCode {
            service: "rooms",
            operation: "rooms.post",
            code: word(),
        });
        for note in [
            SigningNote::Page(CardNote::CannotBeWritten),
            SigningNote::KeyRefused {
                computer: key(),
                by_the_vault: true,
                code: word(),
                reason: Some(word()),
            },
            SigningNote::SecondKeyRefused {
                computer: key(),
                code: word(),
                reason: Some(word()),
            },
            SigningNote::VaultRefused(word()),
            SigningNote::VaultUnsure(None),
            SigningNote::VaultUnsure(Some(word())),
            SigningNote::CardRefused(word()),
        ] {
            notes.push(Note::Signing(note));
        }
        notes.push(Note::UnknownInCard(vec![word()]));
        for view in [
            View::Fonso(text.into()),
            View::Details(text.into()),
            View::Room(text.into()),
            View::Share { query: word() },
            View::Home,
        ] {
            notes.push(Note::Again(view));
        }
        notes.push(Note::AccountRefuses);
        for note in [
            AlertsNote::NotWrapped,
            AlertsNote::NotOpened,
            AlertsNote::SecretsRefused(key(), word()),
            AlertsNote::SecretsUnreadable(key(), word()),
            AlertsNote::KeysNotNamed(key(), phone_link::Refusal::NotNow),
            AlertsNote::KeysUnreadable(key(), word()),
            AlertsNote::NotTaken(key(), KeysRefused::NoKeys),
            AlertsNote::SealsWith(key(), Some(word())),
            AlertsNote::Refused(key(), word()),
            AlertsNote::AddressNotTaken(NotTaken::Other(503)),
        ] {
            notes.push(Note::Alerts(note));
        }
        notes.push(Note::PresenceRefused(key(), word()));
        notes.push(Note::Call(CallNote::GoogleError));
        notes.push(Note::Feature("quotas", word()));
        for note in [
            PermissionsNote::Unreadable(word()),
            PermissionsNote::NotShown(word()),
            PermissionsNote::AnswerUnreadable(word()),
            PermissionsNote::NotPrepared(word()),
            PermissionsNote::NotPublished(word()),
            PermissionsNote::NotRevoked(word()),
        ] {
            notes.push(Note::Permissions(key(), note));
        }
        notes.push(Note::CannotBeDrawn {
            kind: word(),
            version: 3,
        });
        notes.push(Note::PictureNotWritten(word()));
        notes.push(Note::DrawsAmongTheOthers(word()));
        notes
    }

    /// The compiler says here that a new kind of note has to be in [`notes`], too.
    fn number(note: &Note) -> u32 {
        match note {
            Note::Cache(_) => 0,
            Note::PutAside(_) => 1,
            Note::Store(_) => 2,
            Note::AccountUnreadable(_) => 3,
            Note::SignsOut(_) => 4,
            Note::Unreadable { .. } => 5,
            Note::UnreadableBoard { .. } => 6,
            Note::UnreadableHistory { .. } => 7,
            Note::UnreadableRoom { .. } => 8,
            Note::WatchEnded(..) => 9,
            Note::Malformed(_) => 10,
            Note::UnknownCode { .. } => 11,
            Note::Signing(_) => 12,
            Note::UnknownInCard(_) => 13,
            Note::Again(_) => 14,
            Note::AccountRefuses => 15,
            Note::Alerts(_) => 16,
            Note::PresenceRefused(..) => 17,
            Note::Call(_) => 18,
            Note::Feature(..) => 19,
            Note::Permissions(..) => 20,
            Note::CannotBeDrawn { .. } => 21,
            Note::PictureNotWritten(_) => 22,
            Note::DrawsAmongTheOthers(_) => 23,
        }
    }

    fn record(notes: &[Note]) -> String {
        // Two tests use this at the same time, and one must not delete what the other reads.
        static FOLDERS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let number = FOLDERS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let name = format!("phone-core-notes-{}-{number}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&folder);
        let now = Arc::new(Moment::default);
        let recorder = Recorder::new(folder.clone(), now, Arc::new(|_| 0));
        for note in notes {
            recorder.write(words(note));
        }
        let text = recorder.shown().text;
        let _ = std::fs::remove_dir_all(&folder);
        text.to_string()
    }

    #[test]
    fn no_note_brings_a_name_an_address_or_a_key_into_the_record() {
        for private in PRIVATE {
            let notes = notes(private);
            let kinds: std::collections::BTreeSet<_> = notes.iter().map(number).collect();
            assert_eq!(kinds.len(), 24);
            let text = record(&notes);
            // One line says the date.
            assert_eq!(text.lines().count(), notes.len() + 1, "{text}");
            assert!(!text.contains(private), "{private}: {text}");
            for part in private
                .split([' ', '-', '@', ':', '/', '.'])
                .filter(|part| part.len() > 2)
            {
                assert!(!text.contains(part), "{part}: {text}");
            }
        }
    }

    #[test]
    fn a_note_is_understood_without_the_code() {
        let note = Note::PresenceRefused("a key".into(), "not_paired".into());
        let text = record(&[note, Note::Store(Error::Full)]);
        let expected = "1970-01-01\n\
            00:00:00 run 1: computer 1: it doesn't want to hear where the person is: not_paired\n\
            00:00:00 run 1: the storage has refused something: the phone is full\n";
        assert_eq!(text, expected);
    }
}
