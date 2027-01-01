//! Posts in rooms, through the outbox. A post is on the storage before anything else happens with it, and it goes when it
//! can, also after the app was ended.
//!
//! The messages to a Fonso go through the same outbox. What is different for them stands in [`messages`](super::messages).

use std::collections::{BTreeMap, BTreeSet};

use chat_outbox::{
    Action, Address, Answer, Change, Command, ComputerId, Door, ENQUEUE, Event, FonsoId, Found,
    Kept, LeftToSend, Line, Message, MessageId, NotRun, Outbox, Outcome, RETRY_UNSENT, Record,
    Request, RetryModel, Room, RoomShows, Standing, State, To, WriteId,
};
use phone_changes::{ComputerId as Number, Order, Owed, Ticket};
use phone_chat::RetrySelection;
use phone_store::{Error, Field, KeptMessage};
use phone_views::{ComputerKey, Millis, Now};

use super::ends::outcome_for_the_outbox;
use super::pages::Text;
use super::{Do, Doing};
use crate::calls::Call;
use crate::driver::ChangeEnd;
use crate::fields::LONGEST_POST;
use crate::joining::{Beginning, LostPost};
use crate::kotlin::{CommandId, End, Note, Refused};
use crate::pages::{OnMessage, Post};
use crate::replies::text_of;
use crate::storing::{AfterOutbox, Job, OfMessage};

/// The library gives a post up after this time. The outbox then knows best what to do.
const POST: Millis = 30_000;

pub(super) struct Posts {
    outbox: Outbox,
    /// The commands without a reply, by what they are about, the oldest first.
    commands: Vec<(MessageId, Command, Asked)>,
    /// The field that the words of a post come from or go back to, and the computer of its room. Noted with the command.
    pub fields: BTreeMap<MessageId, (Field, ComputerKey)>,
    /// The words of a new message, and the edition of the field that they come from.
    pub words: BTreeMap<MessageId, (Text, u32)>,
    last_ticket: u64,
    /// What waits for its turn, or is out.
    requests: BTreeMap<Ticket, Request>,
    /// Granted retry tickets still waiting for the work loop to refresh the live chat offers.
    granted_retries: Vec<Ticket>,
    /// The last offers told to the outbox, which forgets them on a connection event.
    retry_offers: Vec<(Address, RetryModel)>,
    retry_reads: Vec<(Address, MessageId, MessageId)>,
    listed_changed: bool,
    /// The active session's last reported limits, by computer and operation.
    request_limits: BTreeMap<ComputerKey, BTreeMap<&'static str, usize>>,
    wakes_sleeping: BTreeSet<ComputerKey>,
    /// What the person hears when the last write has failed.
    not_stored: Refused,
    pub unreadable: Vec<MessageId>,
    pub has_news: bool,
    /// The rooms haven't heard yet that the messages are others now.
    pub is_untold: bool,
    /// The initial settled ids and changes that the chats haven't heard yet.
    settled: Option<Vec<MessageId>>,
}

/// A command about a post.
struct Asked {
    id: CommandId,
    /// The room, if it has refused the post. It lists the post until it hears that the person has settled it.
    refused_by: Option<Room>,
}

impl Posts {
    pub fn start(kept: Vec<KeptMessage>, now: Now) -> (Self, Vec<Action>) {
        let kept = kept.into_iter().map(|kept| Kept {
            id: MessageId::new(kept.id),
            record: Record::new(kept.record),
        });
        let found = Found {
            kept: kept.collect(),
            // The person has written to a Fonso, wherever it lives.
            follow: true,
        };
        let (outbox, first) = Outbox::start(found, of_outbox(now));
        let posts = Self {
            has_news: !outbox.all_messages().is_empty(),
            is_untold: !outbox.all_messages().is_empty(),
            settled: Some(outbox.settled_ids()),
            outbox,
            commands: Vec::new(),
            fields: BTreeMap::new(),
            words: BTreeMap::new(),
            last_ticket: 0,
            requests: BTreeMap::new(),
            granted_retries: Vec::new(),
            retry_offers: Vec::new(),
            retry_reads: Vec::new(),
            listed_changed: true,
            request_limits: BTreeMap::new(),
            wakes_sleeping: BTreeSet::new(),
            not_stored: Refused::Storage,
            unreadable: Vec::new(),
        };
        (posts, first)
    }

    pub fn take_settled(&mut self) -> Option<Vec<MessageId>> {
        self.settled.take()
    }

    pub fn request_limit(&self, key: Option<&ComputerKey>, operation: &str) -> usize {
        key.and_then(|key| self.request_limits.get(key))
            .and_then(|by_operation| by_operation.get(operation))
            .copied()
            .unwrap_or_else(|| chat_outbox::default_request_bytes(operation))
    }

    /// A new number for something that asks for a session: a message, a set of notes or a call about a file.
    pub fn next_ticket(&mut self) -> Ticket {
        self.last_ticket += 1;
        Ticket(self.last_ticket)
    }

    /// The posts, for the page of the rooms.
    pub fn in_rooms(&self) -> Vec<Message> {
        let is_post = |message: &&Message| matches!(message.to, To::Room { .. });
        let messages = self.all().into_iter().filter(is_post);
        messages.cloned().collect()
    }

    /// Everything that hasn't arrived for sure, to whomever it is.
    pub fn all(&self) -> Vec<&Message> {
        self.outbox.all_messages()
    }

    /// The messages to this Fonso.
    pub fn of(&self, fonso: FonsoId) -> Vec<&Message> {
        self.outbox.messages(&Line::Fonso(fonso))
    }

    pub fn message(&self, id: &MessageId) -> Option<&Message> {
        self.outbox.message(id)
    }

    /// The Fonsos for whom something waits, also what isn't stored yet.
    pub fn fonsos(&self) -> BTreeSet<FonsoId> {
        self.outbox.fonsos()
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.outbox.wake_at()
    }

    pub fn left_to_send(&self) -> Option<LeftToSend> {
        self.outbox.left_to_send()
    }
}

fn of_outbox(now: Now) -> chat_outbox::Now {
    chat_outbox::Now {
        steady: now.steady,
        real: now.real,
    }
}

fn is_retry(request: &Request) -> bool {
    request.operation == RETRY_UNSENT
}

fn same_chat(at: &Address, key: &ComputerKey, chat: &phone_chat::Address) -> bool {
    at.computer.as_str() == key.as_str() && at.harness == chat.harness && at.session == chat.session
}

impl Doing {
    // The person

    /// The person posts something.
    pub fn posts(&mut self, id: CommandId, computer: &ComputerKey, post: Post, now: Now) {
        if self.number_of(computer).is_none() {
            return self.reply(id, End::Refused(Refused::NotPaired));
        }
        let room = Room {
            computer: ComputerId::new(computer.as_str()),
            room: post.room.as_str().into(),
        };
        // What an earlier core has stored under this id stays as it is, also what it has decided about the switch. With anything else in
        // it, the same command would be taken for another post.
        let known = self.posts.message(&MessageId::new(text_of(id)));
        if known.is_none() && post.text.len() > LONGEST_POST {
            return self.reply(id, End::Refused(Refused::TooLong));
        }
        let urgent = match known.map(|post| &post.to) {
            Some(To::Room { urgent, .. }) => *urgent,
            _ => post.urgent,
        };
        let to = To::Room {
            room,
            urgent,
            answers: post.answers,
        };
        self.writes(id, to, (post.text.into(), post.edition), Vec::new(), now);
    }

    /// The person does something with a message or a post that hasn't arrived for sure.
    ///
    /// One that waits at its computer is taken back from there first, and the reply comes at the end of that.
    pub fn on_message(&mut self, id: CommandId, post: MessageId, what: OnMessage, now: Now) {
        // A stale tap cannot join another command's reply queue under the same id.
        if self
            .posts
            .outbox
            .retry_pairs()
            .any(|(_, id, new)| id == &post || new == &post)
        {
            return self.reply(id, End::Refused(Refused::NotNow));
        }
        let mut refused_by = None;
        if let Some(message) = self.posts.outbox.message(&post) {
            if let To::Room { room, .. } = &message.to
                && let State::Stopped { .. } = message.state
            {
                refused_by = Some(room.clone());
            }
            if what == OnMessage::Edit
                && let Some(field) = self.field_of(&message.to)
            {
                self.posts.fields.insert(post.clone(), field);
            }
        }
        let (command, event) = match what {
            OnMessage::TryNow => (Command::TryNow, Event::TryNow(post.clone())),
            OnMessage::Edit => (Command::Edit, Event::Edit(post.clone())),
            OnMessage::Delete => (Command::Delete, Event::Delete(post.clone())),
            OnMessage::SendAgain => {
                self.may_send_again(post.clone(), now);
                let event = Event::SendAgain {
                    id: post.clone(),
                    // The command's own number, so that the same command twice is one post.
                    new_id: MessageId::new(text_of(id)),
                };
                (Command::SendAgain, event)
            }
        };
        self.asks_the_outbox(id, post, command, refused_by);
        self.tell_outbox(event, now);
    }

    pub(super) fn asks_the_outbox(
        &mut self,
        id: CommandId,
        message: MessageId,
        command: Command,
        refused_by: Option<Room>,
    ) {
        let asked = Asked { id, refused_by };
        self.posts.commands.push((message, command, asked));
    }

    /// The outbox has answered a command.
    fn outbox_answers(&mut self, message: &MessageId, command: Command, answer: Answer, now: Now) {
        // Android has no caller waiting for the result of an import.
        if command == Command::TakeIn {
            return;
        }
        if command == Command::Send && self.share_is_answered(message, &answer, now) {
            return;
        }
        if let Answer::Done(new_id) = &answer {
            match command {
                // One that was taken back from its computer has only stopped, and its words are still to come.
                Command::Edit if self.posts.message(message).is_some() => {}
                Command::Edit | Command::Delete => self.share_goes_on(message, None),
                Command::SendAgain => self.share_goes_on(message, Some(new_id)),
                Command::Send | Command::TryNow | Command::Agree | Command::TakeIn => {}
            }
        }
        let mut asked = self.posts.commands.iter();
        let is_it =
            |(its, what, _): &(MessageId, Command, Asked)| its == message && *what == command;
        let Some(place) = asked.position(is_it) else {
            return;
        };
        let (_, _, asked) = self.posts.commands.remove(place);
        if matches!(command, Command::Send | Command::Edit) {
            self.posts.fields.remove(message);
            self.posts.words.remove(message);
        }
        if command == Command::Delete && matches!(answer, Answer::Done(_)) {
            self.posts.unreadable.retain(|its| its != message);
            self.posts.has_news = true;
        }
        if let Answer::Done(new_id) = &answer
            && let Some(room) = asked.refused_by
        {
            let is_settled = match command {
                Command::Edit | Command::Delete => true,
                // Under the same id it's the same post, and the room hasn't kept a refusal of it.
                Command::SendAgain => new_id != message,
                Command::Send | Command::TryNow | Command::Agree | Command::TakeIn => false,
            };
            if is_settled {
                self.owes_that_a_post_is_settled(&room, message, now);
            }
        }
        let end = self.end_of(&answer);
        self.reply(asked.id, end);
    }

    /// What the app hears when the outbox has answered this.
    pub(super) fn end_of(&self, answer: &Answer) -> End {
        match answer {
            Answer::Done(_) => End::Done,
            Answer::NotStored => End::Refused(self.posts.not_stored.clone()),
            Answer::NotNow => End::Refused(Refused::NotNow),
            Answer::Gone => End::Refused(Refused::Gone),
            Answer::HasArrived => End::Refused(Refused::HasArrived),
            Answer::NotTakenBack => End::Refused(Refused::NotTakenBack),
            Answer::RetryIncomplete => End::Refused(Refused::RetryIncomplete),
            Answer::BadId | Answer::IdInUse | Answer::NoFilesHere => {
                End::Refused(Refused::Malformed)
            }
        }
    }

    fn owes_that_a_post_is_settled(&mut self, room: &Room, post: &MessageId, now: Now) {
        let owed = Owed::PostSettled {
            room: room.room.clone(),
            post: post.as_str().into(),
        };
        self.owe(&room.computer.as_str().into(), owed, now);
    }

    /// The posts that haven't arrived, for the page that asks before they are thrown away.
    pub fn unsent_posts(&self) -> Vec<LostPost> {
        let messages = self.posts.outbox.all_messages().into_iter();
        let unsent = messages.filter(|post| !matches!(post.state, State::Taken { .. }));
        let unsent = unsent.filter_map(|post| match &post.to {
            To::Room { room, .. } => Some(LostPost {
                computer: room.computer.as_str().into(),
                room: room.room.as_str().into(),
                words: Beginning::of(&post.text),
                may_have_arrived: post.has_left_unanswered,
            }),
            To::Fonso { .. } | To::Chat { .. } => None,
        });
        unsent.collect()
    }

    pub fn sent_post(&self, id: &MessageId) -> Option<(&Room, &str)> {
        let message = self.posts.message(id)?;
        let To::Room { room, .. } = &message.to else {
            return None;
        };
        Some((room, &message.text))
    }

    /// How many bytes the words have of all messages and posts that haven't arrived for sure.
    pub fn words_that_wait(&self) -> u64 {
        let messages = self.posts.outbox.all_messages().into_iter();
        let waits = messages.filter(|message| !matches!(message.state, State::Taken { .. }));
        waits.map(|message| message.text.len() as u64).sum()
    }

    // The outbox

    pub(super) fn tell_outbox(&mut self, event: Event, now: Now) {
        self.posts.listed_changed |= matches!(
            &event,
            Event::RetryListed { .. }
                | Event::SendAgain { .. }
                | Event::Stored(_)
                | Event::NotStored(_)
        );
        let actions = self.posts.outbox.handle(event, of_outbox(now));
        self.send_on(actions, now);
    }

    pub fn sync_retry_offers<'a, I>(&mut self, live: impl Fn() -> I, now: Now) -> bool
    where
        I: Iterator<Item = (&'a ComputerKey, &'a phone_chat::Address, RetrySelection<'a>)>,
    {
        // Withdraw moved or stale chats first. An unchanged offer needs no copies of its address or model.
        let mut changed = false;
        let mut i = 0;
        while let Some((at, _)) = self.posts.retry_offers.get(i) {
            if live().any(|(key, chat, _)| same_chat(at, key, chat)) {
                i += 1;
            } else {
                let (chat, _) = self.posts.retry_offers.swap_remove(i);
                self.tell_outbox(Event::RetryOffer { chat, model: None }, now);
                changed = true;
            }
        }
        for (key, chat, selection) in live() {
            let known = self
                .posts
                .retry_offers
                .iter_mut()
                .find(|(at, _)| same_chat(at, key, chat));
            if let Some((_, model)) = &known
                && model.provider == selection.provider
                && model.model == selection.model
                && model.variant.as_deref() == selection.variant
                && model.service_tier.as_deref() == selection.service_tier
            {
                continue;
            }
            let model = RetryModel {
                provider: selection.provider.into(),
                model: selection.model.into(),
                variant: selection.variant.map(str::to_owned),
                service_tier: selection.service_tier.map(str::to_owned),
            };
            let at = match known {
                Some((at, last)) => {
                    last.clone_from(&model);
                    at.clone()
                }
                None => {
                    let at = Address {
                        computer: ComputerId::new(key.as_str()),
                        harness: chat.harness.clone(),
                        session: chat.session.clone(),
                    };
                    self.posts.retry_offers.push((at.clone(), model.clone()));
                    at
                }
            };
            self.tell_outbox(
                Event::RetryOffer {
                    chat: at,
                    model: Some(model),
                },
                now,
            );
            changed = true;
        }
        changed
    }

    /// The watch can announce the new id before the outbox hears the answer.
    pub fn take_retry_pairs(&mut self) -> Option<Vec<(Address, MessageId, MessageId)>> {
        std::mem::take(&mut self.posts.listed_changed).then(|| {
            self.posts
                .outbox
                .retry_pairs()
                .map(|(chat, id, new)| (chat.clone(), id.clone(), new.clone()))
                .collect()
        })
    }

    pub fn take_retry_reads(&mut self) -> Vec<(Address, MessageId, MessageId)> {
        std::mem::take(&mut self.posts.retry_reads)
    }

    pub(super) fn send_on(&mut self, actions: Vec<Action>, now: Now) {
        for action in actions {
            match action {
                Action::Write(write) => {
                    let begin = write.changes.iter().filter_map(|change| match change {
                        Change::Begin {
                            id,
                            files,
                            from: None,
                            ..
                        } if !files.is_empty() => Some((id.clone(), files.clone())),
                        _ => None,
                    });
                    let begin: Vec<_> = begin.collect();
                    let ends = write.changes.iter().map(Change::id);
                    let ends = self.shares.ends(ends, now.real);
                    let changes = write.changes.into_iter();
                    let changes = changes.map(|change| self.of_message(change, now));
                    let changes = changes.chain(ends).collect();
                    self.act(Do::Job(Job::Outbox(write.number, changes)));
                    for (id, files) in begin {
                        self.message_has(&id, &files, now);
                    }
                }
                Action::Send(request) => self.wants_to_send(request, now),
                Action::Reply {
                    id,
                    command,
                    answer,
                } => self.outbox_answers(&id, command, answer, now),
                Action::Changed(id) => {
                    self.message_has_changed(&id);
                    if self.posts.outbox.is_settled(&id) {
                        self.posts.settled.get_or_insert_with(Vec::new).push(id);
                    }
                }
                Action::ReadRetry {
                    chat,
                    previous_id,
                    new_id,
                } => self.posts.retry_reads.push((chat, previous_id, new_id)),
                Action::Unreadable(id) => {
                    self.posts.unreadable.push(id);
                    self.posts.has_news = true;
                }
                Action::UnknownCode {
                    service,
                    operation,
                    code,
                    ..
                }
                | Action::OurMistake {
                    service,
                    operation,
                    code,
                    ..
                } => (self.record)(Note::UnknownCode {
                    service,
                    operation,
                    code,
                }),
                Action::PlaceIsOld(fonso) => self.place_is_old(&fonso, now),
                Action::Files(order) => self.tell_files(order.into(), now),
            }
        }
    }

    /// Adds what the outbox doesn't know: which field the words belong to.
    fn of_message(&self, change: Change, now: Now) -> OfMessage {
        match change {
            Change::Begin {
                id,
                record,
                files,
                from,
            } => {
                if let Some(one) = self.shares.begins(&id, &record, now.real) {
                    return one;
                }
                // One that takes the place of another has neither.
                let (text, edition) = (self.posts.words.get(&id).cloned()).unwrap_or_default();
                OfMessage::Begin {
                    field: self.posts.fields.get(&id).map(|(field, _)| field.clone()),
                    edition,
                    text,
                    id,
                    record,
                    files,
                    from,
                    at: now.real,
                }
            }
            Change::TakeIn {
                id,
                brought,
                record,
                files,
            } => OfMessage::TakeIn {
                id,
                brought,
                record,
                files,
            },
            Change::Keep { id, record } => OfMessage::Keep(id, record),
            Change::Bare { id, record } => OfMessage::Bare(id, record),
            Change::Forget { id } => OfMessage::Forget(id),
            Change::HandBack {
                id,
                record,
                to,
                text,
            } => self.hands_back(id, record, (&to, text), now),
        }
    }

    fn hands_back(
        &self,
        id: MessageId,
        record: Record,
        (to, text): (&To, Text),
        now: Now,
    ) -> OfMessage {
        let (answers, urgent) = match to {
            To::Room {
                answers, urgent, ..
            } => (*answers, *urgent),
            To::Fonso { .. } | To::Chat { .. } => (None, false),
        };
        match self.posts.fields.get(&id).cloned() {
            Some((field, computer)) => OfMessage::HandBack {
                id,
                record,
                field,
                computer,
                text,
                answers,
                urgent,
                at: now.real,
            },
            // Only a command hands words back, and it has noted their field.
            None => OfMessage::Keep(id, record),
        }
    }

    /// The storage has written what the outbox wanted, or couldn't. Nothing of a write that has failed is there.
    ///
    /// It names what only the storage knows then.
    pub fn outbox_was_stored(
        &mut self,
        number: WriteId,
        stored: Result<AfterOutbox, Error>,
        now: Now,
    ) {
        self.posts.not_stored = match stored {
            Err(Error::Full) => Refused::StorageFull,
            Err(Error::OldEdition) => Refused::Changed,
            _ => Refused::Storage,
        };
        let event = match stored {
            Ok(AfterOutbox {
                in_field,
                written_to,
                spoken,
                ..
            }) => {
                if let Some(spoken) = spoken {
                    self.messages.were_said(spoken);
                }
                self.files_are_in_a_field(in_field);
                if let Some(to) = written_to {
                    self.person_has_written(to);
                }
                Event::Stored(number)
            }
            Err(_) => Event::NotStored(number),
        };
        self.tell_outbox(event, now);
    }

    // The way to the computer

    /// The record says by now that it may have left.
    fn wants_to_send(&mut self, request: Request, now: Now) {
        let key = ComputerKey::from(request.computer.as_str());
        if matches!(request.operation, ENQUEUE | RETRY_UNSENT) {
            let bytes = chat_outbox::request_body_bytes(request.operation, request.params.len());
            let max_bytes = self.posts.request_limit(Some(&key), request.operation);
            if bytes > max_bytes {
                let size = chat_outbox::RequestTooLong { bytes, max_bytes };
                return self.tell_outbox(Event::Ended(request.number, size.outcome()), now);
            }
        }
        let Some(computer) = self.number_of(&key) else {
            let gone = Outcome::DidNotRun(NotRun::NoConnection);
            return self.tell_outbox(Event::Ended(request.number, gone), now);
        };
        let ticket = self.posts.next_ticket();
        self.posts.requests.insert(ticket, request);
        self.takes_its_turn(ticket, computer, now);
    }

    /// Something that waits wants to go to this computer. `phone_changes` has the queue, but it knows nothing of a session that is there
    /// only for what waits, or its own things would go there, too.
    pub(super) fn takes_its_turn(&mut self, ticket: Ticket, computer: u32, now: Now) {
        if !self.is_only_for_what_waits(computer) {
            let event = phone_changes::Event::Queue {
                ticket,
                computer: Number(computer),
            };
            self.tell_changes(event, None, now);
        } else if self.here.contains(&computer) {
            self.ticket_is_granted(ticket, now);
        } else {
            self.ticket_did_not_go(ticket, now);
        }
    }

    pub(super) fn ticket_is_granted(&mut self, ticket: Ticket, now: Now) {
        if self.posts.requests.get(&ticket).is_some_and(is_retry) {
            self.posts.granted_retries.push(ticket);
        } else {
            self.ticket_goes(ticket, now);
        }
    }

    pub fn has_granted_retries(&self) -> bool {
        !self.posts.granted_retries.is_empty()
    }

    pub fn dispatch_granted_retries(&mut self, now: Now) {
        for ticket in std::mem::take(&mut self.posts.granted_retries) {
            self.ticket_goes(ticket, now);
        }
    }

    fn ticket_goes(&mut self, ticket: Ticket, now: Now) {
        if self.file_goes(ticket) || self.notes_go(ticket) || self.registration_goes(ticket, now) {
            return;
        }
        let Some(request) = self.posts.requests.get(&ticket) else {
            return;
        };
        if !self.posts.outbox.may_dispatch(request, of_outbox(now)) {
            return if is_retry(request) {
                self.retry_ticket_not_offered(ticket, now)
            } else {
                self.ticket_did_not_go(ticket, now)
            };
        }
        let computer = ComputerKey::from(request.computer.as_str());
        let mut call = Call {
            service: request.service,
            operation: request.operation,
            params: request.params.clone(),
        };
        let sequence = match &request.door {
            Door::Room(room) => Order::room(&room.room),
            Door::Chat(chat) => Order::chat(&chat.session),
        };
        if !is_retry(request)
            && let Some(message) = request.first_try.clone()
        {
            self.wake_for_first_try(&message, &computer);
        }
        if call.operation == ENQUEUE
            && !self.posts.wakes_sleeping.contains(&computer)
            && call.params.contains("\"ageMs\":")
        {
            // The chat request can wait for a ticket while a newer catalog arrives.
            let mut params: serde_json::Map<String, serde_json::Value> =
                serde_json::from_str(&call.params).expect("the outbox writes a JSON object");
            params.remove("ageMs");
            call.params = serde_json::Value::Object(params).to_string();
        }
        self.sends_a_ticket(ticket, computer, sequence, call, None, POST);
    }

    fn retry_ticket_not_offered(&mut self, ticket: Ticket, now: Now) {
        if let Some(request) = self.posts.requests.remove(&ticket) {
            let outcome = Outcome::DidNotRun(NotRun::NotOffered);
            self.tell_outbox(Event::Ended(request.number, outcome), now);
        }
    }

    pub(super) fn ticket_did_not_go(&mut self, ticket: Ticket, now: Now) {
        if self.file_did_not_go(ticket, now)
            || self.notes_did_not_go(ticket, now)
            || self.registration_did_not_go(ticket, now)
        {
            return;
        }
        if let Some(request) = self.posts.requests.remove(&ticket) {
            self.posts
                .granted_retries
                .retain(|granted| *granted != ticket);
            let gone = Outcome::DidNotRun(NotRun::NoConnection);
            self.tell_outbox(Event::Ended(request.number, gone), now);
        }
    }

    /// The outbox decides about the message, `chat_files` about the file, or `phone_notes` about the set.
    pub(super) fn ticket_ended(&mut self, ticket: Ticket, end: ChangeEnd, now: Now) {
        let end = self.file_ended(ticket, end, now);
        let end = end.and_then(|end| self.notes_ended(ticket, end, now));
        let Some(end) = end.and_then(|end| self.registration_ended(ticket, end, now)) else {
            return;
        };
        if let Some(request) = self.posts.requests.remove(&ticket) {
            let outcome = self.outcome_of_a_post(&request, end);
            let event = Event::Ended(request.number, outcome);
            self.tell_outbox(event, now);
        }
    }

    fn outcome_of_a_post(&mut self, request: &Request, end: ChangeEnd) -> Outcome {
        if matches!(request.operation, ENQUEUE | RETRY_UNSENT)
            && let ChangeEnd::Ran(phone_changes::Answer::Refused {
                code,
                detail,
                message,
            }) = &end
        {
            let bytes = chat_outbox::request_body_bytes(request.operation, request.params.len());
            let size = detail
                .as_ref()
                .and_then(|detail| serde_json::from_slice(detail).ok())
                .and_then(|detail| chat_outbox::RequestTooLong::from_refusal(code, &detail))
                .or_else(|| {
                    let max_bytes = chat_outbox::LEGACY_REQUEST_BYTES;
                    (code == "invalid_request"
                        && bytes > max_bytes
                        && message.as_deref() == Some("request exceeds 64 KiB"))
                    .then_some(chat_outbox::RequestTooLong { bytes, max_bytes })
                });
            if let Some(size) = size {
                let key = ComputerKey::from(request.computer.as_str());
                self.posts
                    .request_limits
                    .entry(key)
                    .or_default()
                    .insert(request.operation, size.max_bytes);
                return size.outcome();
            }
        }
        outcome_for_the_outbox(end)
    }

    /// A new session may be to another release of the service.
    pub(super) fn forget_request_limits(&mut self, key: &ComputerKey) {
        self.posts.request_limits.remove(key);
    }

    // The computers

    pub(super) fn stands(&mut self, computer: &ComputerKey, standing: Standing, now: Now) {
        if standing != Standing::Here {
            self.posts.wakes_sleeping.remove(computer);
        }
        self.posts
            .retry_offers
            .retain(|(at, _)| at.computer.as_str() != computer.as_str());
        let computer = ComputerId::new(computer.as_str());
        self.tell_outbox(Event::Computer(computer.clone(), standing), now);
        if standing != Standing::Here {
            while let Some(place) = self.posts.granted_retries.iter().position(|ticket| {
                self.posts
                    .requests
                    .get(ticket)
                    .is_some_and(|request| request.computer == computer)
            }) {
                let ticket = self.posts.granted_retries.remove(place);
                self.retry_ticket_not_offered(ticket, now);
            }
        }
        self.tell_files(chat_files::Event::Computer(computer, standing), now);
    }

    pub fn knows_server_wake_on(&mut self, number: u32, wakes: bool, now: Now) {
        if let Some(key) = self.key_of(number) {
            self.knows_server_wake(&key, wakes, now);
        }
    }

    pub fn knows_server_wake(&mut self, computer: &ComputerKey, wakes: bool, now: Now) {
        let changed = if wakes {
            self.posts.wakes_sleeping.insert(computer.clone())
        } else {
            self.posts.wakes_sleeping.remove(computer)
        };
        if changed {
            self.tell_outbox(
                Event::WakesSleeping(ComputerId::new(computer.as_str()), wakes),
                now,
            );
        }
    }

    pub(super) fn server_wakes_sleeping(&self, computer: &ComputerKey) -> bool {
        self.posts.wakes_sleeping.contains(computer)
    }

    /// Says which computers are paired: each of those that are, and each other one that a message or a post is for or
    /// may have reached. A new one is away until it has a session.
    pub(super) fn tell_posts_of_the_paired(&mut self, now: Now) {
        let rooms = self.posts.all().into_iter();
        let rooms = rooms.filter_map(|message| match &message.to {
            To::Room { room, .. } => Some(room.computer.as_str().into()),
            // The one that is asked to give it back needn't be the one where the Fonso is by now.
            To::Fonso { .. } | To::Chat { .. } => {
                message.taking_back?;
                Some(message.went_to.as_ref()?.computer.as_str().into())
            }
        });
        let left = self.posts.left_to_send().unwrap_or_default().computers;
        let left = left.into_keys().map(|computer| computer.as_str().into());
        let mut meant: BTreeSet<ComputerKey> = rooms.chain(left).collect();
        meant.extend(self.messages.computers().cloned());
        meant.extend(self.computers.iter().map(|(_, key)| key.clone()));
        for key in meant {
            if self
                .number_of(&key)
                .is_none_or(|number| self.refusing_phone.contains(&number))
            {
                self.stands(&key, Standing::NotPaired, now);
            } else if !self.has_session(&key) {
                self.stands(&key, Standing::Away, now);
            }
        }
    }

    /// What an answer of a computer shows of a room: its events, and the posts that it hasn't passed on.
    pub fn room_shows(&mut self, shows: RoomShows, now: Now) {
        self.tell_outbox(Event::RoomShows(shows), now);
    }

    /// The posts of one room, for a test.
    #[cfg(test)]
    pub(super) fn posts_in(&self, computer: &str, room: &str) -> Vec<Message> {
        let line = chat_outbox::Line::Room(Room {
            computer: ComputerId::new(computer),
            room: room.into(),
        });
        let messages = self.posts.outbox.messages(&line);
        messages.into_iter().cloned().collect()
    }
}
