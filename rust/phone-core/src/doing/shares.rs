//! What the person shares from another app: one message for each target, all of them kept in one step or none.
//!
//! # The way of a share
//!
//! | Step | On the disk | When the app ends right after it |
//! |---|---|---|
//! | Kotlin has copied a file and says so | a line that names it | the window comes back and finds the file by the number of the share |
//! | "Send" | one write: every message with lines of its own for the files, "was sent" in the line of the share, to whom was written | the window comes back, a second "Send" is recognized by the number, and the sheet shows what became of the first |
//! | the messages go | as with every message | the outbox goes on |
//!
//! The messages are made here and nowhere else, and their ids follow from the number of the share. Everything after that is
//! the outbox's: a share has no rule of its own about when something goes again or stops.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use chat_files::File;
use chat_outbox::{Answer, Event, FileId, Letter, Message, MessageId, State, To, WaitsFor, Why};
use phone_store::{Error, Field, KeptShare, SentFile};
use phone_views::{ComputerKey, ComputerName, Millis, Now};

use super::facts::SeenChat;
use super::files::file_of;
use super::{Do, Doing};
use crate::kotlin::{CommandId, End, Refused};
use crate::replies::{id_of, text_of};
use crate::sharing::{Became, InShare, SentShare, ShareNumber, ShareTo, ToShare, names_in};
use crate::storing::{Job, OfMessage, SharedLine};

/// So long the sheet says that a message is on its way. Whoever waits for a slow network longer than that hears that it goes
/// later, which is true: it's on the disk.
const SENDING: Millis = 3_000;

/// Where a target is at the moment of the tap.
pub(crate) enum SharePlace {
    Fonso(SeenChat),
    /// The computer that serves the room now.
    Room(ComputerKey),
}

pub(super) struct Shares {
    /// Those that were sent, and to whom.
    sent: BTreeMap<ShareNumber, Vec<ShareTo>>,
    /// Those that are just being stored.
    going: BTreeMap<ShareNumber, Going>,
    /// The messages of those, until the outbox has answered.
    messages: BTreeMap<MessageId, OneOf>,
    /// The one that the open sheet shows.
    sheet: Option<Sheet>,
    /// When the sheet has something else to say although nothing happens.
    wakes: Option<Millis>,
    /// To whom the person has last written, the last one first, and whether that has changed since somebody asked.
    written_to: Vec<Field>,
    writes_to_others: bool,
}

struct Going {
    /// Everybody who waits for the end of it.
    commands: Vec<CommandId>,
    to: Vec<ShareTo>,
    /// The first answer that wasn't a yes.
    refused: Option<Answer>,
    /// So many messages have no answer yet.
    left: usize,
}

/// What the storage has to know of a message that is one of several.
struct OneOf {
    share: ShareNumber,
    /// To whom it is, by the field for it.
    to: Field,
    files: Vec<SharedLine>,
}

struct Sheet {
    share: ShareNumber,
    /// Until then a message without an answer is on its way.
    sending_until: Millis,
    targets: Vec<Target>,
}

struct Target {
    to: ShareTo,
    message: MessageId,
    /// This core has seen the message. When it's gone after that, it has arrived, unless the person has ended it.
    was_there: bool,
    was_ended: bool,
}

/// The id of the message to the target in this place.
fn message_id(share: ShareNumber, place: usize) -> MessageId {
    MessageId::new(format!("{}-s{place}", text_of(share)))
}

/// Whether a message is the one that began under this id. When its files go into the project after all, the outbox gives it an
/// id that is made of the old one.
fn is_it(began: &MessageId, id: &MessageId) -> bool {
    let rest = id.as_str().strip_prefix(began.as_str());
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with("-p"))
}

impl Shares {
    pub fn start(kept: Vec<KeptShare>, written_to: Vec<Field>) -> Self {
        let sent = kept.into_iter().filter_map(|share| {
            // What another version of the app has written was sent all the same, and only nobody can say to whom.
            let to = serde_json::from_str(&share.sent?).unwrap_or_default();
            Some((id_of(&share.number)?, to))
        });
        Self {
            sent: sent.collect(),
            going: BTreeMap::new(),
            messages: BTreeMap::new(),
            sheet: None,
            wakes: None,
            written_to,
            writes_to_others: true,
        }
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.wakes
    }

    /// The first record of a message, if it's one of a share.
    pub fn begins(
        &self,
        id: &MessageId,
        record: &chat_outbox::Record,
        at: Millis,
    ) -> Option<OfMessage> {
        let its = self.messages.get(id)?;
        Some(OfMessage::BeginShared {
            id: id.clone(),
            record: record.clone(),
            share: text_of(its.share),
            files: its.files.clone(),
            to: its.to.clone(),
            at,
        })
    }

    /// What ends a write with these messages: for each share in it, that it was sent.
    pub fn ends<'a>(
        &self,
        messages: impl Iterator<Item = &'a MessageId>,
        at: Millis,
    ) -> Vec<OfMessage> {
        let shares = messages.filter_map(|id| Some(self.messages.get(id)?.share));
        let shares: BTreeSet<ShareNumber> = shares.collect();
        let ends = shares.into_iter().filter_map(|share| {
            let to = &self.going.get(&share)?.to;
            Some(OfMessage::IsShared {
                share: text_of(share),
                sent: serde_json::to_string(to).expect("it has only texts"),
                at,
            })
        });
        ends.collect()
    }
}

impl Doing {
    // The person

    /// The person has tapped "Send" in the sheet. `places` has where each target is now, in their order, and `None` for one
    /// that no paired computer has any more.
    ///
    /// **The number of the share decides whether this was done before, and not the number of the command:** when the app has
    /// ended in between, the person taps once more, and that's another command.
    pub fn shares(
        &mut self,
        id: CommandId,
        share: ToShare,
        places: Vec<Option<SharePlace>>,
        now: Now,
    ) {
        let staged = share.staged;
        if let Some(going) = self.shares.going.get_mut(&staged) {
            return going.commands.push(id);
        }
        if self.shares.sent.contains_key(&staged) {
            self.opens_the_sheet(staged, now);
            return self.reply(id, End::Done);
        }
        let known = self.files.named(&share.given.files);
        let text = match share.check(&known) {
            Ok(text) => text,
            Err(why) => return self.reply(id, End::Refused(why)),
        };
        let Some(places) = places.into_iter().collect::<Option<Vec<_>>>() else {
            return self.reply(id, End::Refused(Refused::NotPaired));
        };

        let text: Arc<str> = text.into();
        let names = names_in(staged, &known);
        let (mut letters, mut to) = (Vec::new(), Vec::new());
        for (number, (target, place)) in share.to.into_iter().zip(places).enumerate() {
            let message = message_id(staged, number);
            let (its, field, target) = match (target, place) {
                (ShareTo::Fonso(fonso), SharePlace::Fonso(chat)) => {
                    // First, so that it can go with the same write that stores it.
                    self.fonso_is_at(chat, now);
                    self.is_for(&message, &fonso);
                    let field = Field::Fonso(fonso.clone());
                    (self.to_fonso(&fonso), field, ShareTo::Fonso(fonso))
                }
                (ShareTo::Room { room, .. }, SharePlace::Room(on)) => {
                    let its = To::Room {
                        room: chat_outbox::Room {
                            computer: chat_outbox::ComputerId::new(on.as_str()),
                            room: room.as_str().into(),
                        },
                        urgent: false,
                        answers: None,
                    };
                    let field = Field::Room(room.clone());
                    (its, field, ShareTo::Room { room, on })
                }
                _ => return self.reply(id, End::Refused(Refused::Malformed)),
            };
            // Each message brings the same bytes to its own computer, so its files have ids of their own.
            let files = known.iter().zip(&names).map(|(file, name)| SharedLine {
                staged: file.id.clone(),
                id: FileId::new(format!("{}-s{number}", file.id)),
                name: name.clone(),
            });
            let files: Vec<SharedLine> = files.collect();
            for (file, line) in known.iter().zip(&files) {
                self.file_was_attached(File {
                    id: line.id.clone(),
                    name: line.name.clone(),
                    ..file.clone()
                });
            }
            letters.push(Letter {
                id: message.clone(),
                to: its,
                text: text.clone(),
                files: files.iter().map(|line| line.id.clone()).collect(),
                written: now.real,
            });
            to.push(target);
            let one = OneOf {
                share: staged,
                to: field,
                files,
            };
            self.shares.messages.insert(message, one);
        }
        let going = Going {
            commands: vec![id],
            to,
            refused: None,
            left: letters.len(),
        };
        self.shares.going.insert(staged, going);
        self.tell_outbox(Event::SendTogether(letters), now);
    }

    /// The outbox has answered for a message. Says whether it's one of a share.
    ///
    /// All of them are in one write, so they all have the same answer. **Only when each has been kept, the person hears so.**
    pub(super) fn share_is_answered(
        &mut self,
        message: &MessageId,
        answer: &Answer,
        now: Now,
    ) -> bool {
        let Some(OneOf { share, .. }) = self.shares.messages.remove(message) else {
            return false;
        };
        let Some(going) = self.shares.going.get_mut(&share) else {
            return true;
        };
        going.left = going.left.saturating_sub(1);
        if !matches!(answer, Answer::Done(_)) {
            going.refused.get_or_insert(answer.clone());
        }
        if going.left > 0 {
            return true;
        }
        let Some(going) = self.shares.going.remove(&share) else {
            return true;
        };
        let end = match going.refused {
            Some(answer) => self.end_of(&answer),
            None => {
                self.shares.sent.insert(share, going.to);
                self.opens_the_sheet(share, now);
                if let Some(sheet) = &mut self.shares.sheet {
                    sheet.sending_until = now.steady.saturating_add(SENDING);
                    self.shares.wakes = Some(sheet.sending_until);
                }
                End::Done
            }
        };
        for command in going.commands {
            self.reply(command, end.clone());
        }
        true
    }

    /// Asks the storage what stands in a share. The answer comes with [`share_was_read`](Self::share_was_read).
    pub fn reads_a_share(&mut self, id: CommandId, staged: ShareNumber) {
        self.act(Do::Job(Job::ReadShare(id, staged)));
    }

    pub fn share_was_read(
        &mut self,
        id: CommandId,
        staged: ShareNumber,
        files: Result<Vec<SentFile>, Error>,
        now: Now,
    ) {
        let Ok(files) = files else {
            return self.reply(id, End::Refused(Refused::Storage));
        };
        let was_sent = self.shares.sent.contains_key(&staged);
        if was_sent {
            self.opens_the_sheet(staged, now);
        }
        let mut files: Vec<File> = files.into_iter().map(file_of).collect();
        let names = names_in(staged, &files);
        for (file, name) in files.iter_mut().zip(names) {
            file.name = name;
        }
        self.reply(id, End::Staged(Box::new(InShare { files, was_sent })));
    }

    // The sheet

    /// The sheet shows what becomes of this share from now on. One that it shows already stays as it is.
    fn opens_the_sheet(&mut self, share: ShareNumber, now: Now) {
        if (self.shares.sheet.as_ref()).is_some_and(|sheet| sheet.share == share) {
            return;
        }
        let to = self.shares.sent.get(&share).cloned().unwrap_or_default();
        let targets = to.into_iter().enumerate().map(|(place, to)| {
            let message = message_id(share, place);
            Target {
                was_there: self.message_from(&message).is_some(),
                was_ended: false,
                message,
                to,
            }
        });
        self.shares.sheet = Some(Sheet {
            share,
            sending_until: now.steady,
            targets: targets.collect(),
        });
    }

    /// The person looks at something else.
    pub fn sheet_is_left(&mut self) {
        self.shares.sheet = None;
        self.shares.wakes = None;
    }

    pub(super) fn shares_tick(&mut self) {
        // The sheet is made anew after each turn, so waking up is all that was needed.
        self.shares.wakes = None;
    }

    /// The person has ended a message in its chat, or it goes on under another id.
    pub(super) fn share_goes_on(&mut self, message: &MessageId, new_id: Option<&MessageId>) {
        let sheet = self.shares.sheet.iter_mut();
        for target in sheet.flat_map(|sheet| &mut sheet.targets) {
            if is_it(&target.message, message) {
                match new_id {
                    Some(new_id) => target.message = new_id.clone(),
                    None => target.was_ended = true,
                }
            }
        }
    }

    /// The message that began under this id, as it stands now.
    fn message_from(&self, began: &MessageId) -> Option<&Message> {
        self.posts.message(began).or_else(|| {
            let mut all = self.posts.all().into_iter();
            all.find(|message| is_it(began, &message.id))
        })
    }

    /// What became of the share that the sheet shows.
    pub fn sent_share(
        &self,
        now: Now,
        words: &phone_feature::causes::outbox::Words,
        room_title: impl Fn(&phone_views::RoomId) -> Option<Arc<str>>,
    ) -> Option<SentShare> {
        let sheet = self.shares.sheet.as_ref()?;
        let targets = sheet.targets.iter().map(|target| {
            let became = match self.message_from(&target.message) {
                Some(message) => self.became(
                    message,
                    now.steady < sheet.sending_until,
                    words,
                    &room_title,
                ),
                None if target.was_there && !target.was_ended => Became::Sent,
                None => Became::Gone,
            };
            (target.to.clone(), became)
        });
        Some(SentShare {
            staged: sheet.share,
            to: targets.collect(),
        })
    }

    fn became(
        &self,
        message: &Message,
        is_new: bool,
        words: &phone_feature::causes::outbox::Words,
        room_title: impl FnOnce(&phone_views::RoomId) -> Option<Arc<str>>,
    ) -> Became {
        match &message.state {
            State::Taken { .. } => Became::Sent,
            State::Stopped {
                why: Why::MayHaveArrived,
                ..
            } => Became::MayHaveArrived,
            State::Stopped { why, .. } => {
                let title = match &message.to {
                    To::Room { room, .. } => {
                        room_title(&phone_views::RoomId::from(room.room.as_str()))
                    }
                    _ => None,
                };
                Became::Refused {
                    why: words
                        .show(message, title.as_deref())
                        .says
                        .map(|says| says.text.unwrap_or(says.title)),
                    room_has_ended: *why == Why::RoomEnded,
                }
            }
            State::OnItsWay | State::Waiting { .. } if is_new => Became::Sending,
            State::OnItsWay | State::Waiting { .. } => Became::Later {
                computer: self.computer_of(message),
            },
        }
    }

    /// The name of the computer that a message waits for.
    fn computer_of(&self, message: &Message) -> Option<Arc<ComputerName>> {
        let computer = match (&message.state, &message.to) {
            (
                State::Waiting {
                    what:
                        WaitsFor::Computer(computer)
                        | WaitsFor::Service(computer)
                        | WaitsFor::Restore(computer)
                        | WaitsFor::Answer(computer),
                    ..
                },
                _,
            ) => computer.clone(),
            (_, To::Room { room, .. }) => room.computer.clone(),
            (_, To::Chat { chat, .. }) => chat.computer.clone(),
            (_, To::Fonso { fonso, .. }) => self.address_of(&fonso.as_str().into())?.computer,
        };
        let mut computers = self.seen.computers.iter();
        let its = computers.find(|its| its.key.as_str() == computer.as_str())?;
        Some(its.name.clone())
    }

    // To whom the person has last written

    /// The storage has written to whom the person has written, and these are all of them now.
    pub(super) fn person_has_written(&mut self, to: Vec<Field>) {
        if self.shares.written_to != to {
            self.shares.written_to = to;
            self.shares.writes_to_others = true;
        }
    }

    pub fn written_to(&self) -> &[Field] {
        &self.shares.written_to
    }

    /// Whether [`written_to`](Self::written_to) has something else to say than when this was asked last.
    pub fn writes_to_others(&mut self) -> bool {
        std::mem::take(&mut self.shares.writes_to_others)
    }
}
