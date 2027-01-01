//! Messages to a Fonso, through the same outbox as the posts in rooms, see [`posts`](super::posts).
//!
//! A message is for a Fonso and not for a computer, so somebody has to say where its chat is. The lists of all computers
//! say it, and [`Meeting`](crate::meeting::Meeting) looks it up for each Fonso that a message is for:
//!
//! | The lists say | The outbox hears | And then |
//! |---|---|---|
//! | it lives on a paired computer and has a session there | `At` | the message goes, also when the Fonso isn't running. Its computer says so itself then |
//! | it's on its way to another computer or another program | `Moving` | it waits, half an hour at most |
//! | a computer says that it's on one that isn't paired | `Moving` | the same, because for the person it's the same |
//! | a computer says that it's in the archive | `Archived` | it stops at once |
//! | nothing since the start, something contradictory, or no session | `Unknown` | it waits, and can be ended |
//!
//! When a computer refuses a message because the Fonso isn't there any more, the phone's lists are old, and they are read
//! once more.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use chat_outbox::{
    Address, Command, ComputerId, Event, FileId, FonsoId as Whose, Letter, Message, MessageId,
    Mode, Place, State, TakingBack, To, Why,
};
use phone_store::Field;
use phone_views::{ChatOf, ComputerKey, FonsoId, Millis, Now};

use super::facts::{SeenChat, Sleep};
use super::pages::Text;
use super::taps::Out;
use super::{Do, Doing};
use crate::chatting::RefusedElsewhere;
use crate::driver::{ChangeEnd, ChangeNumber, Order};
use crate::joining::{Beginning, LostMessage};
use crate::kotlin::{CommandId, End, Refused};
use crate::pages::{OnMessage, ToFonso, Unarrived};
use crate::replies::text_of;

/// The lists that say where the Fonsos are aren't read again sooner than this after the last time. A computer can say with
/// each try that a Fonso is moving, and the move takes as long as it takes.
const LISTS: Millis = 10_000;

#[derive(Default)]
pub(super) struct Messages {
    /// Where each Fonso is that a message is for, as the outbox was told last.
    chats: BTreeMap<FonsoId, SeenChat>,
    /// Whom each message is for. Of one that is gone, the outbox doesn't know it any more.
    whose: BTreeMap<MessageId, FonsoId>,
    /// The Fonsos whose chats take a message into the turn that is running.
    steers: BTreeSet<FonsoId>,
    /// The Fonsos about whose messages there's something new to show.
    news: BTreeSet<FonsoId>,
    /// The Fonsos that aren't where the lists have them.
    is_old: BTreeSet<FonsoId>,
    lists_read: Option<Millis>,
    /// How often something of the messages has changed.
    changes: u64,
    /// The messages that hold words which the person has said.
    spoken: BTreeSet<MessageId>,
    /// The messages that were sent from a field since the start, by the ids under which the person has sent them.
    new: BTreeSet<MessageId>,
    /// Messages that went out before a list from their connection could say whether to wake the Fonso.
    wakes_waiting: BTreeMap<FonsoId, Vec<(ComputerKey, Millis)>>,
    /// The phone's own latest Sleep wins over a message written before it.
    slept_at: BTreeMap<FonsoId, Millis>,
    /// Picks up "Send again"'s own moment even when the protocol requires retaining the message ID.
    again_at: BTreeMap<MessageId, Millis>,
    /// What became of the last wake attempt, while the list still has the person's hold.
    wakes: BTreeMap<FonsoId, (ComputerKey, ChangeNumber, bool)>,
}

impl Messages {
    pub fn wake_at(&self) -> Option<Millis> {
        let read = self.lists_read.filter(|_| !self.is_old.is_empty())?;
        Some(read.saturating_add(LISTS))
    }

    /// These messages hold words that the person has said, and no others.
    pub fn were_said(&mut self, messages: Vec<String>) {
        self.spoken = messages.into_iter().map(MessageId::new).collect();
        self.changes += 1;
    }

    /// The computers on which the Fonsos are that messages are for.
    pub fn computers(&self) -> impl Iterator<Item = &ComputerKey> {
        self.chats.values().filter_map(|chat| chat.on.as_ref())
    }
}

/// The place of a chat in the words of the outbox.
fn place_of(chat: &ChatOf) -> Place {
    match chat {
        ChatOf::At {
            computer,
            harness,
            session,
        } => Place::At(Address {
            computer: ComputerId::new(computer.as_str()),
            harness: harness.clone(),
            session: session.clone(),
        }),
        ChatOf::Moving => Place::Moving,
        ChatOf::OutOfReach => Place::OutOfReach,
        ChatOf::Archived => Place::Archived,
        ChatOf::Unknown => Place::Unknown,
    }
}

fn fonso_in(to: &To) -> Option<FonsoId> {
    match to {
        To::Fonso { fonso, .. } => Some(fonso.as_str().into()),
        To::Chat { .. } | To::Room { .. } => None,
    }
}

impl Doing {
    pub(super) fn sleep_tapped(&mut self, tap: &phone_changes::Tap, now: Now) {
        if let phone_changes::Tap::SetDnd(phone_changes::SetDnd {
            whom: phone_changes::Whom::Asleep(fonso),
            ..
        }) = tap
        {
            self.messages
                .slept_at
                .insert(fonso.as_str().into(), now.real);
        }
    }

    pub(super) fn sleep_list_is_old(&mut self, key: &ComputerKey) {
        for chat in self
            .messages
            .chats
            .values_mut()
            .filter(|chat| chat.on.as_ref() == Some(key))
        {
            chat.sleep = Sleep::Unknown;
        }
        self.messages.wakes_waiting.retain(|_, waiting| {
            waiting.retain(|(computer, _)| computer != key);
            !waiting.is_empty()
        });
    }

    pub(super) fn wake_for_first_try(&mut self, id: &MessageId, computer: &ComputerKey) {
        let Some(message) = self.posts.message(id) else {
            return;
        };
        let Some(fonso) = fonso_in(&message.to) else {
            return;
        };
        let written = self
            .messages
            .again_at
            .remove(id)
            .or_else(|| self.messages.again_at.remove(&message.first_id))
            .unwrap_or(message.written);
        if self.server_wakes_sleeping(computer) {
            return;
        }
        let list = self
            .messages
            .chats
            .get(&fonso)
            .filter(|chat| chat.on.as_ref() == Some(computer));
        match list.map_or(Sleep::Unknown, |chat| chat.sleep) {
            Sleep::Unknown => self
                .messages
                .wakes_waiting
                .entry(fonso)
                .or_default()
                .push((computer.clone(), written)),
            Sleep::Person | Sleep::Restart => self.wake_for_message(&fonso, computer, written),
            Sleep::No => {}
        }
    }

    pub(super) fn may_send_again(&mut self, id: MessageId, now: Now) {
        if self.posts.message(&id).is_some_and(|message| {
            matches!(message.to, To::Fonso { .. }) && message.offers.send_again
        }) {
            self.messages.again_at.insert(id, now.real);
        }
    }

    fn wake_for_message(&mut self, fonso: &FonsoId, computer: &ComputerKey, written: Millis) {
        if self.server_wakes_sleeping(computer)
            || self
                .messages
                .slept_at
                .get(fonso)
                .is_some_and(|at| *at > written)
        {
            return;
        }
        let clear = phone_changes::ClearDnd {
            whom: phone_changes::Whom::Asleep(fonso.to_string()),
        };
        let call = clear.beside_message();
        let number = self.next_change();
        self.taps.out.insert(number, Out::Wake(fonso.clone()));
        self.messages
            .wakes
            .insert(fonso.clone(), (computer.clone(), number, false));
        self.has_news_of_messages(fonso.clone());
        self.act(Do::Order(Order::Change {
            report_handoff: false,
            session: None,
            change: number,
            computer: computer.clone(),
            sequence: phone_changes::Order::DO_NOT_DISTURB,
            call: crate::calls::Call {
                service: call.service,
                operation: call.operation,
                params: call.params,
            },
            time: 10_000,
            piece: None,
        }));
    }

    pub(super) fn wake_ended(&mut self, fonso: FonsoId, change: ChangeNumber, end: ChangeEnd) {
        let Some((computer, _, failed)) = self
            .messages
            .wakes
            .get_mut(&fonso)
            .filter(|(_, its, _)| *its == change)
        else {
            return;
        };
        *failed = !matches!(&end, ChangeEnd::Ran(answer) if phone_changes::ClearDnd::woke_beside_message(answer));
        let computer = computer.clone();
        if matches!(end, ChangeEnd::Unknown(_))
            && let Some(number) = self.number_of(&computer)
        {
            // A fresh list, not a second clear, decides what a lost answer did.
            self.act(Do::ReadFleetAfterWake(number));
        }
        self.has_news_of_messages(fonso);
    }

    pub(crate) fn still_asleep(&self, fonso: &FonsoId) -> bool {
        let Some((computer, _, true)) = self.messages.wakes.get(fonso) else {
            return false;
        };
        self.messages
            .chats
            .get(fonso)
            .is_some_and(|chat| chat.on.as_ref() == Some(computer) && chat.sleep == Sleep::Person)
    }

    // The person

    /// What a plain chat message takes and what its computer takes. The id on a draft has the same length as the one on a send.
    pub(crate) fn message_size(
        &self,
        id: CommandId,
        chat: &SeenChat,
        text_bytes: usize,
    ) -> chat_outbox::RequestTooLong {
        let (harness, session) = match &chat.chat {
            ChatOf::At {
                harness, session, ..
            } => (harness.as_str(), session.as_str()),
            _ => ("", ""),
        };
        let mode = self
            .messages
            .steers
            .contains(&chat.fonso)
            .then_some(Mode::Steer);
        let bytes = chat_outbox::message_body_bytes(
            &MessageId::new(text_of(id)),
            harness,
            session,
            mode,
            text_bytes,
        );
        let max_bytes = self
            .posts
            .request_limit(chat.on.as_ref(), chat_outbox::ENQUEUE);
        chat_outbox::RequestTooLong { bytes, max_bytes }
    }

    /// The person sends a message to a Fonso, which is at `chat` now.
    ///
    /// One that is given `again` may have been stored by an earlier core, with files that the field doesn't have any more. The
    /// outbox knows it then, and otherwise the storage finds out what isn't there.
    pub fn writes_to_a_fonso(
        &mut self,
        id: CommandId,
        to: ToFonso,
        chat: SeenChat,
        again: bool,
        now: Now,
    ) {
        let ToFonso {
            fonso,
            text,
            edition,
            files,
        } = to;
        if text.trim().is_empty() && files.is_empty() {
            return self.reply(id, End::Refused(Refused::Malformed));
        }
        // One that is known already was stored before, and a second "no" would leave its words in two places.
        let is_known = self.posts.message(&MessageId::new(text_of(id))).is_some();
        if !is_known {
            let size = self.message_size(id, &chat, chat_outbox::json_text_bytes(&text));
            if size.bytes > size.max_bytes {
                return self.reply(id, End::Refused(Refused::MessageTooLong(size)));
            }
        }
        // First, so that it can go with the same write that stores it.
        self.fonso_is_at(chat, now);
        if !again && let Err(why) = self.may_go(&fonso, &files) {
            return self.reply(id, End::Refused(Refused::Files(why)));
        }
        let to = self.to_fonso(&fonso);
        self.writes(id, to, (text.into(), edition), files, now);
    }

    /// Only an edit takes the message over. A retry leaves the original and its files on the computer.
    pub fn on_message_of_another_device(
        &mut self,
        id: CommandId,
        its: RefusedElsewhere,
        what: OnMessage,
        now: Now,
    ) {
        // While nobody knows where the chat is, nobody can be asked for it.
        let Some(chat) = its.chat else {
            return self.reply(id, End::Refused(Refused::NotNow));
        };
        let to = self.to_fonso(&its.fonso);
        let (command, event) = match (what, its.edit) {
            (OnMessage::SendAgain, None) => (
                Command::SendAgain,
                Event::RetryListed {
                    id: its.id.clone(),
                    new_id: MessageId::new(text_of(id)),
                    to,
                    chat,
                    refusal: its.refusal,
                },
            ),
            (OnMessage::Edit, Some(text)) => {
                self.is_for(&its.id, &its.fonso);
                let letter = Letter {
                    to,
                    id: its.id.clone(),
                    text: text.into(),
                    files: Vec::new(),
                    written: its.written.unwrap_or(now.real),
                };
                (Command::Edit, Event::TakeOver { letter, chat })
            }
            _ => return self.reply(id, End::Refused(Refused::NotNow)),
        };
        self.asks_the_outbox(id, its.id, command, None);
        self.tell_outbox(event, now);
    }

    /// The Fonso as an outbox needs it for a message that is written now.
    pub(super) fn to_fonso(&self, fonso: &FonsoId) -> To {
        To::Fonso {
            fonso: Whose::new(fonso.as_str()),
            mode: (self.messages.steers.contains(fonso)).then_some(Mode::Steer),
        }
    }

    /// Notes whom a message is for that the outbox doesn't know yet.
    pub(super) fn is_for(&mut self, message: &MessageId, fonso: &FonsoId) {
        self.messages.whose.insert(message.clone(), fonso.clone());
    }

    /// Hands something that the person has written in a field to the outbox. What they share from another app is written in no
    /// field, and [`shares`](super::shares) makes its letters. With the edition of the field that the words come from.
    pub(super) fn writes(
        &mut self,
        id: CommandId,
        to: To,
        (text, edition): (Text, u32),
        files: Vec<FileId>,
        now: Now,
    ) {
        let message = MessageId::new(text_of(id));
        if let Some(field) = self.field_of(&to) {
            self.posts.fields.insert(message.clone(), field);
            (self.posts.words).insert(message.clone(), (text.clone(), edition));
        }
        if let Some(fonso) = fonso_in(&to) {
            self.messages.whose.insert(message.clone(), fonso);
            self.messages.new.insert(message.clone());
        }
        self.asks_the_outbox(id, message.clone(), Command::Send, None);
        let letter = Letter {
            id: message,
            to,
            text,
            files,
            written: now.real,
        };
        self.tell_outbox(Event::Send(letter), now);
    }

    /// The field that such words come from and go back to, and the computer that its draft names.
    pub(super) fn field_of(&self, to: &To) -> Option<(Field, ComputerKey)> {
        match to {
            To::Room { room, .. } => {
                let field = Field::Room(room.room.as_str().into());
                Some((field, room.computer.as_str().into()))
            }
            To::Fonso { .. } => {
                let fonso = fonso_in(to)?;
                let on = self.messages.chats.get(&fonso);
                let on = on.and_then(|chat| chat.on.clone());
                // A draft goes with its computer when that one is unpaired. While nobody knows where the Fonso is, there's
                // none with which it could go.
                Some((Field::Fonso(fonso), on.unwrap_or_else(|| "".into())))
            }
            // A worker's chat. No page writes to one yet.
            To::Chat { .. } => None,
        }
    }

    // Where the Fonsos are

    /// The computer that has this Fonso by the last word of the lists, also when nobody knows its chat.
    pub(super) fn last_computer_of(&self, fonso: &FonsoId) -> Option<&ComputerKey> {
        self.messages.chats.get(fonso)?.on.as_ref()
    }

    /// The Fonsos of all messages, whose chats the lists have to name.
    pub(super) fn fonsos_with_messages(&self) -> BTreeSet<FonsoId> {
        let messages = self.posts.all().into_iter();
        let mut fonsos: BTreeSet<FonsoId> = messages
            .filter_map(|message| fonso_in(&message.to))
            .collect();
        let waiting = self.posts.fonsos().into_iter();
        fonsos.extend(waiting.map(|fonso| fonso.as_str().into()));
        fonsos.extend(self.messages.wakes_waiting.keys().cloned());
        fonsos.extend(self.messages.wakes.keys().cloned());
        fonsos
    }

    pub(super) fn fonsos_were_seen(&mut self, now: Now) {
        for chat in self.seen.chats.clone() {
            if (chat.on.as_ref()).is_some_and(|on| self.has_yet_to_say_it(on)) {
                continue;
            }
            self.fonso_is_at(chat, now);
        }
    }

    /// The address of the chat of this Fonso, as far as it's known.
    pub(super) fn address_of(&self, fonso: &FonsoId) -> Option<Address> {
        match place_of(&self.messages.chats.get(fonso)?.chat) {
            Place::At(address) => Some(address),
            Place::Moving | Place::OutOfReach | Place::Archived | Place::Unknown => None,
        }
    }

    pub fn fonso_is_at(&mut self, mut chat: SeenChat, now: Now) {
        let before = self.messages.chats.get(&chat.fonso);
        chat.place_was_read |= before.is_some_and(|before| before.place_was_read);
        if before == Some(&chat) {
            return;
        }
        let place_was_read = chat.place_was_read;
        let fonso = chat.fonso.clone();
        let sleep = chat.sleep;
        let on = chat.on.clone();
        let was_still_asleep = self.still_asleep(&fonso);
        let event = Event::Fonso(Whose::new(chat.fonso.as_str()), place_of(&chat.chat));
        self.messages.chats.insert(chat.fonso.clone(), chat);
        if sleep != Sleep::Unknown {
            if sleep != Sleep::Person {
                self.messages.wakes.remove(&fonso);
            }
            if let Some(waiting) = self.messages.wakes_waiting.remove(&fonso)
                && matches!(sleep, Sleep::Person | Sleep::Restart)
            {
                for (computer, written) in waiting {
                    if Some(&computer) == on.as_ref() {
                        self.wake_for_message(&fonso, &computer, written);
                    }
                }
            }
        }
        if was_still_asleep != self.still_asleep(&fonso) {
            self.has_news_of_messages(fonso);
        }
        if place_was_read {
            self.tell_outbox(event, now);
        }
    }

    /// A computer says that this Fonso isn't where the lists have it.
    pub(super) fn place_is_old(&mut self, fonso: &Whose, now: Now) {
        self.messages.is_old.insert(fonso.as_str().into());
        self.reads_the_lists_again(now);
    }

    pub(super) fn reads_the_lists_again(&mut self, now: Now) {
        if self.messages.wake_at().is_some_and(|at| at > now.steady) {
            return;
        }
        for fonso in std::mem::take(&mut self.messages.is_old) {
            self.messages.lists_read = Some(now.steady);
            self.act(Do::PlaceIsOld(fonso));
        }
    }

    // What the chat says

    /// Whether the chat of this Fonso takes a message into the turn that is running, by the facts that the computer names
    /// for it. Until somebody says so, messages go without a word about it, and the computer decides.
    ///
    /// Whoever reads the chat says it. It counts for messages that are written afterwards: a repeat must be the same.
    pub fn chat_takes(&mut self, fonso: &FonsoId, steer: bool) {
        if steer {
            self.messages.steers.insert(fonso.clone());
        } else {
            self.messages.steers.remove(fonso);
        }
    }

    /// The open chat of this Fonso says with which model it answers next. **Nobody else does:** the lists of the computers name none, and
    /// about a chat that isn't open nothing is heard until somebody opens it. The outbox compares it with the one that it knew before.
    pub fn chat_answers_with(&mut self, fonso: &FonsoId, model: String, now: Now) {
        let fonso = Whose::new(fonso.as_str());
        self.tell_outbox(Event::AnswersWith { fonso, model }, now);
    }

    /// What the chat says of the messages that went there.
    ///
    /// Without it, a message that was taken stays on the phone as it is, for thirty days at most, which harms nothing.
    pub fn chat_shows(&mut self, shows: chat_outbox::ChatShows, now: Now) {
        self.tell_outbox(Event::ChatShows(shows), now);
    }

    /// Whether messages that wait in this chat can be taken back.
    pub fn chat_gives_back(&mut self, chat: Address, is_offered: bool, now: Now) {
        self.tell_outbox(Event::ChatTakesBack { chat, is_offered }, now);
    }

    // What is shown

    /// At the start: there is something to show of every message that is kept.
    pub fn has_news_of_all_messages(&mut self) {
        self.messages.news = self.fonsos_with_messages();
        self.messages.changes += 1;
    }

    /// The messages to this Fonso that its chat doesn't show yet, in their order.
    pub fn messages_of(&self, fonso: &FonsoId) -> Vec<Unarrived> {
        let messages = self.posts.of(Whose::new(fonso.as_str())).into_iter();
        messages
            .map(|message| Unarrived {
                files: self.files.named(&message.files),
                progress: self.progress_of(message),
                is_spoken: self.messages.spoken.contains(&message.id),
                is_new: self.messages.new.contains(&message.first_id),
                message: message.clone(),
            })
            .collect()
    }

    /// The Fonsos of whose messages [`messages_of`](Self::messages_of) has something else to say than when this was asked
    /// last.
    pub fn take_news_of_messages(&mut self) -> BTreeSet<FonsoId> {
        std::mem::take(&mut self.messages.news)
    }

    /// The newly settled ids, including those restored from storage at startup.
    pub fn take_settled_messages(&mut self) -> Option<Vec<MessageId>> {
        self.posts.take_settled()
    }

    /// The messages that have stopped by themselves without ever reaching a computer, for each Fonso: the id of each and since when.
    ///
    /// One that the person has taken back has stopped, too, and that's no news to them. And of one that may have arrived nobody can say
    /// that it couldn't be sent. What becomes of one that its computer had taken is said in the chat alone: that is how the person wants
    /// it.
    pub fn stopped_messages(&self) -> BTreeMap<FonsoId, Vec<(String, Millis)>> {
        let mut stopped = BTreeMap::<_, Vec<_>>::new();
        for message in self.posts.all() {
            if let State::Stopped { why, since, .. } = &message.state
                && !matches!(why, Why::TakenBack | Why::MayHaveArrived)
                && message.went_to.is_none()
                && let Some(fonso) = fonso_in(&message.to)
            {
                let its = (message.id.as_str().to_owned(), *since);
                stopped.entry(fonso).or_default().push(its);
            }
        }
        stopped
    }

    /// Something else is to be shown of this message or post, or nothing any more.
    pub(super) fn message_has_changed(&mut self, id: &MessageId) {
        let is_there = self.posts.message(id).is_some();
        match self.fonso_of(id) {
            Some(fonso) if is_there => {
                self.messages.whose.insert(id.clone(), fonso.clone());
                self.has_news_of_messages(fonso);
            }
            Some(fonso) => {
                self.messages.whose.remove(id);
                self.has_news_of_messages(fonso);
            }
            None => {
                self.posts.has_news = true;
                self.posts.is_untold = true;
            }
        }
    }

    /// Whom this message is for. `None` for a post.
    pub(super) fn fonso_of(&self, id: &MessageId) -> Option<FonsoId> {
        match self.posts.message(id) {
            Some(message) => fonso_in(&message.to),
            None => self.messages.whose.get(id).cloned(),
        }
    }

    pub(super) fn has_news_of_messages(&mut self, fonso: FonsoId) {
        self.messages.news.insert(fonso);
        self.messages.changes += 1;
    }

    /// It rises whenever the messages, or how far their files are, may have changed.
    pub fn changes_of_messages(&self) -> u64 {
        self.messages.changes
    }

    /// The photos of the messages that the outbox still has, by their checksums, each with its file on the phone. When the
    /// outbox lets a message go, its files are deleted.
    pub fn photos_of_messages(&self) -> Vec<(String, PathBuf)> {
        let messages = self.posts.all().into_iter();
        let files = messages.flat_map(|message| self.files.named(&message.files));
        let photos = files.filter(|file| file.mime.starts_with("image/"));
        photos
            .map(|file| (file.sha256.clone(), self.files.path_of(&file)))
            .collect()
    }

    /// The messages that haven't arrived, for the page that asks before they are thrown away. One that the person is taking back
    /// is among them: soon its words may be nowhere else.
    pub fn unsent_messages(&self) -> Vec<LostMessage> {
        let is_unsent = |message: &&Message| {
            !matches!(message.state, State::Taken { .. })
                || matches!(message.taking_back, Some(TakingBack::Edit))
        };
        let messages = self.posts.all().into_iter().filter(is_unsent);
        let lost = messages.filter_map(|message| {
            let fonso = fonso_in(&message.to)?;
            let on = self.messages.chats.get(&fonso);
            Some(LostMessage {
                computer: on.and_then(|chat| chat.on.clone()),
                fonso,
                words: Beginning::of(&message.text),
                files: message.files.len(),
                may_have_arrived: message.has_left_unanswered,
            })
        });
        lost.collect()
    }
}
