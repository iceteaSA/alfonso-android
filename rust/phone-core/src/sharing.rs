//! Sharing from another app: what goes between this crate and the sheet, the rule that makes one message of everything, and the
//! two pages that come out of it.
//!
//! The sheet is a second window of the same app. So what is shared becomes an ordinary message in the ordinary outbox, one
//! for each target, and from then on it has nothing special any more. What happens before that stands in
//! [`doing::shares`](crate::doing).
//!
//! | Page | What it's made of |
//! |---|---|
//! | [`View::Share`] | the lists of all computers, to whom the person has last written, and what became of the last share |
//! | [`View::Shortcuts`] | the first four Fonsos of the same list |

use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

use chat_files::{File, Limits};
use chat_outbox::{FileId, FileTrouble};
use phone_store::Field;
use phone_views::{
    ComputerKey, ComputerName, Face, FonsoId, RoomId, ShareFonso, ShareRoom, ShareTargets,
};
use serde::{Deserialize, Serialize};

use crate::fields::LONGEST_POST;
use crate::kotlin::{Batch, Content, Refused, View};
use crate::work::Work;

/// So many targets one share goes to at most.
const TARGETS: usize = 8;

/// So many photos and other files together go with one share.
const FILES: usize = 4;

/// Android shows no more Fonsos than this above the apps.
const SHORTCUTS: usize = 4;

/// The number of a share. Kotlin makes it, at random, when the sheet opens, and keeps it with the window: Android can end the
/// app and bring the window back, and then everything is found by this number.
///
/// **A number is sent once,** whatever happens to the app in between.
pub type ShareNumber = u64;

/// To whom something is shared, as the rows of the sheet name them.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShareTo {
    /// A Fonso, wherever it lives.
    Fonso(#[serde(with = "text")] FonsoId),
    /// A room.
    Room {
        /// The room.
        #[serde(with = "text")]
        room: RoomId,
        /// The computer of its row. If another one serves the room by now, the post goes there.
        #[serde(with = "text")]
        on: ComputerKey,
    },
}

/// The ids of `phone_merge` as texts.
mod text {
    use std::fmt::Display;

    use serde::{Deserialize as _, Deserializer, Serializer};

    pub fn serialize<T: Display, S: Serializer>(id: &T, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(id)
    }

    pub fn deserialize<'de, T: From<String>, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<T, D::Error> {
        String::deserialize(deserializer).map(T::from)
    }
}

/// What the other app has given, as Android names it.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Shared {
    /// `EXTRA_SUBJECT`: the title of a web page, most of the time.
    pub title: Option<String>,
    /// Every text, in the order given. One that is only a web address becomes a link.
    pub texts: Vec<String>,
    /// The files, by the ids with which [`Kind::Stage`](crate::Kind::Stage) has told of them, in their order. **All of them,**
    /// so that a share whose files are gone never goes as words alone.
    pub files: Vec<FileId>,
}

/// Without the words.
impl fmt::Debug for Shared {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Shared({} texts, {:?})", self.texts.len(), self.files)
    }
}

impl Shared {
    /// The words of the message: the note, then the link, then the text, with an empty line between them. Nothing is there
    /// twice: neither the address nor its title comes once more as a text.
    ///
    /// The sheet has the same rule in Kotlin (`exchange/`, `SharedWords.kt`), to show what will go out and whether it's too long. Both
    /// have to pass the cases in `fixtures/shared-words.txt`.
    pub fn message(&self, note: &str) -> String {
        let is_filled = |text: &&str| !text.is_empty();
        let texts = self.texts.iter().map(|text| text.trim());
        let mut texts: Vec<&str> = texts.filter(is_filled).collect();
        let link = texts.iter().position(|text| is_web_address(text));
        let link = link.map(|place| texts.remove(place));
        let title = self.title.as_deref().map(str::trim).filter(is_filled);
        let title = title.filter(|_| link.is_some());
        let mut seen: BTreeSet<&str> = link.into_iter().chain(title).collect();
        let link = link.map(|link| match title.filter(|title| *title != link) {
            Some(title) => format!("[{}]({link})", escaped(title)),
            None => link.to_owned(),
        });
        let note = Some(note.trim().to_owned()).filter(|note| !note.is_empty());
        let texts = texts.into_iter().filter(|text| seen.insert(text));
        let parts: Vec<String> = (note.into_iter())
            .chain(link)
            .chain(texts.map(str::to_owned))
            .collect();
        parts.join("\n\n")
    }

    /// Whether this and the note together aren't too long for one message to a Fonso. When they are, "Send" stays grey. A room takes less,
    /// and refuses the share with [`Refused::TooLong`].
    pub fn fits(&self, note: &str) -> bool {
        let text = chat_outbox::json_text_bytes(&self.message(note));
        // A share doesn't have a destination yet. Once the chat and files are known, the outbox measures the actual request.
        let size = chat_outbox::message_body_bytes(
            &chat_outbox::MessageId::new(crate::replies::text_of(0)),
            "",
            "",
            None,
            text,
        );
        size <= chat_outbox::default_request_bytes(chat_outbox::ENQUEUE)
    }
}

/// Whether a text is a web address and nothing else.
fn is_web_address(text: &str) -> bool {
    let Some((scheme, rest)) = text.split_once("://") else {
        return false;
    };
    let is_web = scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https");
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    is_web && !host.is_empty() && !text.contains(|it: char| it.is_whitespace() || it.is_control())
}

/// Brackets and backslashes in a title would end or break the link's name.
fn escaped(title: &str) -> String {
    let mut escaped = String::with_capacity(title.len());
    for letter in title.chars() {
        if matches!(letter, '[' | ']' | '\\') {
            escaped.push('\\');
        }
        escaped.push(letter);
    }
    escaped
}

/// The person has tapped "Send" in the sheet.
#[derive(Clone, PartialEq, Eq)]
pub struct ToShare {
    /// The share.
    pub staged: ShareNumber,
    /// What the person has written to it.
    pub note: String,
    /// What the other app has given.
    pub given: Shared,
    /// To whom, one to eight, in the order in which they were chosen.
    pub to: Vec<ShareTo>,
}

/// Without the words.
impl fmt::Debug for ToShare {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            staged, given, to, ..
        } = self;
        write!(f, "ToShare({staged}, {given:?} to {to:?})")
    }
}

impl ToShare {
    /// The words and the files of every message, or why it can't go. `known` are those of its files that this phone knows.
    pub(crate) fn check(&self, known: &[File]) -> Result<String, Refused> {
        let targets: BTreeSet<&ShareTo> = self.to.iter().collect();
        let is_well_made = (1..=TARGETS).contains(&self.to.len()) && targets.len() == self.to.len();
        let has_room = self.to.iter().any(|to| matches!(to, ShareTo::Room { .. }));
        let text = self.given.message(&self.note);
        let files = &self.given.files;
        if !is_well_made
            || (text.is_empty() && files.is_empty())
            // The sheet doesn't let anybody choose a room for a file.
            || (has_room && !files.is_empty())
        {
            return Err(Refused::Malformed);
        }
        let is_too_long_for_a_room = has_room && text.len() > LONGEST_POST;
        if !self.given.fits(&self.note) || is_too_long_for_a_room {
            return Err(Refused::TooLong);
        }
        if files.len() > FILES {
            return Err(Refused::Files(FileTrouble::TooMany));
        }
        if known.len() != files.len() {
            return Err(Refused::Files(FileTrouble::NotOnThisDevice));
        }
        // What the chat of a single Fonso takes isn't looked at. Its message stops then, and the others go.
        Limits::default().check(known).map_err(Refused::Files)?;
        Ok(text)
    }
}

/// The names under which the Fonsos get these files of a share, and the sheet shows them. Two are never the same, because on a
/// computer they would look like one file.
pub(crate) fn names_in(staged: ShareNumber, files: &[File]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let names = files.iter().enumerate().map(|(place, file)| {
        if !file.name.is_empty() && seen.insert(file.name.to_lowercase()) {
            return file.name.clone();
        }
        let what = if file.mime.starts_with("image/") {
            "photo"
        } else {
            "file"
        };
        // The number is random, so its last eight digits differ from share to share, too.
        let mark = staged & 0xffff_ffff;
        let number = place + 1;
        let ending = ending_of(&file.name).or_else(|| ending_of(&file.stored_as));
        let ending = ending.map(|its| format!(".{its}")).unwrap_or_default();
        format!("Shared {what} {mark:08x}-{number}{ending}")
    });
    names.collect()
}

fn ending_of(name: &str) -> Option<&str> {
    let (_, ending) = name.rsplit_once('.')?;
    let is_one =
        (1..=8).contains(&ending.len()) && ending.bytes().all(|it| it.is_ascii_alphanumeric());
    is_one.then_some(ending)
}

/// What stands in a share, the answer to [`Kind::ReadStaged`](crate::Kind::ReadStaged).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InShare {
    /// Its files in their order, with the names under which they are sent. Empty for one that nobody has staged anything for,
    /// that was thrown away, or that has lain here for more than a day.
    pub files: Vec<File>,
    /// It was sent already, and [`ShareFacts::sent`] says what became of it. Nothing of it can be changed or sent again.
    pub was_sent: bool,
}

/// The content of [`View::Share`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShareFacts {
    /// The Fonsos that can be written to and fit the search, those to whom the person has last written first.
    pub fonsos: Vec<ShareFonso>,
    /// The same for the rooms. They take words only.
    pub rooms: Vec<ShareRoom>,
    /// What became of the share that was sent from the sheet. `None` before that. It names its share, because a second sheet can
    /// follow the first one without any other page between them.
    pub sent: Option<SentShare>,
}

/// What became of a share.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SentShare {
    /// The share.
    pub staged: ShareNumber,
    /// Each target, in the order in which they were chosen.
    pub to: Vec<(ShareTo, Became)>,
}

/// What became of the message to one target. It's on the disk in any case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Became {
    /// It's on its way.
    Sending,
    /// It waits, and goes by itself as soon as this computer can be reached. Also said when a computer hasn't answered within
    /// three seconds, because nobody has to wait for a slow network.
    Later {
        /// The computer. `None` while nobody knows where the Fonso is.
        computer: Option<Arc<ComputerName>>,
    },
    /// The computer has taken it.
    Sent,
    /// It was refused, or it can't go. It stands in the chat with its reason and its files, and never goes again by itself.
    Refused {
        /// The reason only: the person can act on it in the chat or room, not in this sheet.
        why: Option<sentences::Sentence>,
        /// A room that has ended can't take the post again.
        room_has_ended: bool,
    },
    /// Nobody can find out whether it has arrived.
    MayHaveArrived,
    /// It isn't on the phone any more: it has arrived long ago, or the person has thrown it away in the chat. Only for a share
    /// that was sent a while ago.
    Gone,
}

/// A Fonso for Android's own share sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortcut {
    /// The Fonso. The sheet opens with it chosen.
    pub fonso: FonsoId,
    /// Its name.
    pub name: Arc<str>,
    /// Its picture, for the icon.
    pub face: Face,
}

/// The two pages with what the app has of them.
#[derive(Default)]
pub(crate) struct Sharing {
    /// Everybody, whatever the search says.
    targets: ShareTargets,
    /// Some computer has said what runs there. Until then an empty list says nothing.
    are_known: bool,
    /// The last batch of the sheet.
    page: Option<(View, ShareFacts)>,
    revision: u64,
    shortcuts: Option<Vec<Shortcut>>,
    shortcuts_revision: u64,
}

impl Sharing {
    /// The app has lost the page of the sheet or the shortcuts.
    pub fn start_over(&mut self, view: &View) {
        match view {
            View::Shortcuts => self.shortcuts = None,
            _ => self.page = None,
        }
    }

    /// A batch with these shortcuts, if the app has others.
    fn shortcuts(&mut self, shortcuts: Vec<Shortcut>) -> Option<Batch> {
        if self.shortcuts.as_ref() == Some(&shortcuts) {
            return None;
        }
        self.shortcuts = Some(shortcuts.clone());
        self.shortcuts_revision += 1;
        Some(Batch {
            view: View::Shortcuts,
            revision: self.shortcuts_revision,
            content: Content::Shortcuts(shortcuts),
        })
    }

    /// The phone has left its account. A name mustn't stay in Android's sheet for somebody who no longer has the app's data.
    pub fn nobody_is_left(&mut self) -> Batch {
        self.shortcuts = None;
        let batch = self.shortcuts(Vec::new());
        batch.expect("the app has never got it from this core")
    }
}

impl Work {
    /// Hands out what is new for the sheet and for Android's shortcuts.
    pub(crate) fn tells_of_sharing(&mut self) {
        let (Some(meeting), Some(doing)) = (&mut self.meeting, &mut self.doing) else {
            return;
        };
        // Both are asked, because each forgets with that what it had to say.
        let differs = [meeting.share_may_differ(), doing.writes_to_others()];
        if differs.contains(&true) {
            let (mut fonsos, mut rooms) = (Vec::new(), Vec::new());
            for field in doing.written_to() {
                match field {
                    Field::Fonso(fonso) => fonsos.push(fonso.clone()),
                    Field::Room(room) => rooms.push(room.clone()),
                }
            }
            (self.sharing.targets, self.sharing.are_known) = meeting.share_targets(&fonsos, &rooms);
        }
        if self.sharing.are_known && self.shared.has_room(&View::Shortcuts) {
            let first = self.sharing.targets.fonsos.iter().take(SHORTCUTS);
            let shortcuts = first.map(|its| Shortcut {
                fonso: its.fonso.clone(),
                name: its.name.clone(),
                face: its.face.clone(),
            });
            let shortcuts = shortcuts.collect();
            if let Some(batch) = self.sharing.shortcuts(shortcuts) {
                self.shared.tell(batch);
            }
        }
        if let View::Share { query } = &self.view {
            let ShareTargets { fonsos, rooms } = self.sharing.targets.found_by(query);
            let facts = ShareFacts {
                fonsos,
                rooms,
                sent: doing.sent_share(self.ran.now(), &self.outbox_words, |room| {
                    meeting.room_title(room)
                }),
            };
            let page = (self.view.clone(), facts);
            if self.sharing.page.as_ref() != Some(&page) && self.shared.has_room(&self.view) {
                self.sharing.revision += 1;
                self.shared.tell(Batch {
                    view: self.view.clone(),
                    revision: self.sharing.revision,
                    content: Content::Share(Box::new(page.1.clone())),
                });
                self.sharing.page = Some(page);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn given(title: Option<&str>, texts: &[&str]) -> Shared {
        Shared {
            title: title.map(Into::into),
            texts: texts.iter().map(|text| (*text).into()).collect(),
            files: Vec::new(),
        }
    }

    /// The cases that the sheet has to pass, too: it shows the same words before they are sent.
    #[test]
    fn a_message_is_the_note_then_the_link_then_the_text() {
        let lines = include_str!("../fixtures/shared-words.txt").lines();
        let cases: Vec<_> = lines.filter(|line| !line.starts_with('#')).collect();
        assert_eq!(cases.len(), 26, "every case is read");
        for case in cases {
            let parts: Vec<String> = case.split('\t').map(unwritten).collect();
            let [title, note, message, texts @ ..] = &parts[..] else {
                panic!("{case}: a part is missing");
            };
            let title = Some(title.as_str()).filter(|title| *title != "-");
            let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
            assert_eq!(given(title, &texts).message(note), *message, "{case}");
        }
    }

    /// A part of a case, without the marks that its file needs.
    fn unwritten(part: &str) -> String {
        let mut text = String::new();
        let mut signs = part.chars();
        while let Some(sign) = signs.next() {
            text.push(match sign {
                '\\' => match signs.next() {
                    Some('n') => '\n',
                    Some('u') => {
                        let digits: String = signs.by_ref().take(4).collect();
                        let number = u32::from_str_radix(&digits, 16).unwrap();
                        char::from_u32(number).unwrap()
                    }
                    other => other.unwrap(),
                },
                sign => sign,
            });
        }
        text
    }

    #[test]
    fn the_length_is_that_of_the_whole_message() {
        // The note adds three letters and two escaped line breaks to the body.
        let empty_with_note = r#"{"method":"session.enqueue_user_message","params":{"clientMessageId":"0000000000000000","harness":"","session":"","text":"abc\n\n"}}"#;
        let bytes = 1_048_576 - empty_with_note.len();
        let text = "\"".repeat(bytes / 2) + if bytes % 2 == 1 { "a" } else { "" };
        let long = given(None, &[&text]);
        assert!(long.fits("") && long.fits("abc"));
        assert!(!long.fits("abcd"));
    }

    fn file(name: &str, stored_as: &str, mime: &str) -> File {
        File {
            id: FileId::new(stored_as),
            stored_as: stored_as.into(),
            name: name.into(),
            mime: mime.into(),
            size: 1,
            sha256: "c3".repeat(32),
            long_side: None,
        }
    }

    #[test]
    fn each_file_of_a_share_has_a_name_of_its_own() {
        let files = [
            file("photo.jpg", "a.jpg", "image/jpeg"),
            file("Photo.jpg", "b.jpg", "image/jpeg"),
            file("", "c.png", "image/png"),
            file("", "d", "application/pdf"),
        ];
        let names = names_in(0x1234_5678_3f9a_12bc, &files);
        let expected = [
            "photo.jpg",
            "Shared photo 3f9a12bc-2.jpg",
            "Shared photo 3f9a12bc-3.png",
            "Shared file 3f9a12bc-4",
        ];
        assert_eq!(names, expected);
    }

    #[test]
    fn what_a_share_may_carry() {
        let ada = || ShareTo::Fonso("ada".into());
        let kitchen = || ShareTo::Room {
            room: "kitchen".into(),
            on: "studio".into(),
        };
        let photo = |number: usize| file("", &format!("{number}.jpg"), "image/jpeg");
        let check = |to: Vec<ShareTo>, words: &str, files: &[File], known: &[File]| {
            let mut given = given(None, &[words]);
            given.files = files.iter().map(|file| file.id.clone()).collect();
            let share = ToShare {
                staged: 1,
                note: String::new(),
                given,
                to,
            };
            share.check(known)
        };
        let photos: Vec<File> = (0..5).map(photo).collect();
        let refused = |why| Err(Refused::Files(why));
        assert_eq!(
            check(vec![ada(), kitchen()], "Look", &[], &[]),
            Ok("Look".into())
        );
        assert_eq!(
            check(vec![ada()], "", &photos[..4], &photos[..4]),
            Ok(String::new())
        );
        assert_eq!(
            check(vec![ada()], "", &photos, &photos),
            refused(FileTrouble::TooMany)
        );
        assert_eq!(
            check(vec![ada()], "Look", &photos[..2], &photos[..1]),
            refused(FileTrouble::NotOnThisDevice)
        );
        let large = File {
            size: 20 * 1024 * 1024 + 1,
            ..photo(0)
        };
        let limit = Some(20 * 1024 * 1024);
        let large = std::slice::from_ref(&large);
        assert_eq!(
            check(vec![ada()], "", large, large),
            refused(FileTrouble::TooLarge { limit })
        );
        let long = "a".repeat(chat_outbox::default_request_bytes(chat_outbox::ENQUEUE) + 1);
        assert_eq!(check(vec![ada()], &long, &[], &[]), Err(Refused::TooLong));

        let nine = (0..9).map(|number| ShareTo::Fonso(format!("f{number}").as_str().into()));
        let nine: Vec<_> = nine.collect();
        assert_eq!(
            check(nine[..8].to_vec(), "Look", &[], &[]),
            Ok("Look".into())
        );
        for (to, words, files) in [
            (vec![], "Look", &photos[..0]),
            (nine, "Look", &photos[..0]),
            (vec![ada(), ada()], "Look", &photos[..0]),
            (vec![ada()], " ", &photos[..0]),
            (vec![ada(), kitchen()], "Look", &photos[..1]),
        ] {
            assert_eq!(check(to, words, files, files), Err(Refused::Malformed));
        }
    }
}
