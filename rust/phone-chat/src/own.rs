//! The person's own messages that haven't reached the Fonso, as far as this phone's outbox has them.
//!
//! They stand under everything else, in the order in which they were sent, and the shared rules put them there
//! ([`Unsent`]). The entry that the computer has of a message bears the message's id, so it has the same row: the row stays from
//! the tap to the end, and only says something else.
//!
//! | The list has | The row says |
//! |---|---|
//! | no entry of this id | [`Own`]: what the outbox says of the message |
//! | an entry that waits, was refused, or of which nobody knows | the same, as long as the outbox has it. Else [`Person`](crate::Person) with the entry's words for it: the message was written on another device |
//! | an entry that the Fonso has | [`Person`](crate::Person), with the words and the files that were sent |
//!
//! What goes back to the outbox is what the entry of each message says. When the list has no entry for a message that has left the
//! phone, its computer is asked for it by its id, once for each time that the chat's watch is opened. When the person has given up a
//! message that was refused, the computer is told to take it back, because its entry would stay on all devices.
//!
//! **One that the person has taken back while it waited** has no entry any more, but its words are still in the outbox until the page
//! wants them ([`chat_outbox::Why::TakenBack`]). The shared rules let go of a message when its entry is withdrawn, and never
//! show one of this name again. So its row goes on under another name, as after "Send again".

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use alfonso_chat::clock::{Zone, written_at};
use alfonso_chat::list::shared::{Held, Kind, State, View};
use alfonso_chat::list::shown::Unsent;
use alfonso_chat::list::{thing, wire};
use alfonso_chat::rows::items::{Item, Sending, SendingKind, User};
use alfonso_chat::words::quoting;
use chat_outbox::{Message, MessageId, NotRun, Offers, Others, Outcome, Shows, TakingBack};
use serde_json::{Value, json};

use crate::asking::Calls;
use crate::events::{Address, Failure, Millis, Now, Number, OwnMessage, Service};
use crate::names;
use crate::rest::Rest;
use crate::rows::{Deletes, Key, Own, OwnRow, Stays};
use crate::turn::{Pause, Turn};

/// So many messages can be named in one call.
const MOST: usize = 100;

/// What a call is about.
#[derive(Debug)]
enum For {
    /// How these messages stand.
    Asks(Vec<String>),
    /// That these are taken back.
    TakesBack(Vec<String>),
}

/// What the computer has said about one message.
#[derive(Debug)]
struct Said {
    shows: Shows,
    /// The list that it was said from, and how far that was.
    log: String,
    as_of: u64,
}

impl Said {
    /// Whether the outbox can hear of it. A message that has arrived loses its row there, so the list that is drawn has to be as
    /// far as the one that says so. After a new history it takes several reads to get there.
    fn counts(&self, held: &Held) -> bool {
        let far = held
            .resume(View::Full)
            .or_else(|| held.resume(View::Simple));
        self.shows != Shows::Arrived
            || far.is_some_and(|(log, as_of)| log == self.log && as_of >= self.as_of)
    }
}

/// Whether the person has taken it back while it waited at its computer.
fn is_taken_back(message: &Message) -> bool {
    let state = &message.state;
    matches!(state, chat_outbox::State::Stopped { why, .. } if *why == chat_outbox::Why::TakenBack)
}

/// The person's own messages for one page.
#[derive(Default)]
pub(crate) struct Mine {
    messages: Vec<OwnMessage>,
    /// For the shared rules, in the order of the messages.
    pub unsent: Vec<Unsent>,
    /// What the outbox was told of each message last.
    told: BTreeMap<String, Shows>,
    /// What the computer has said to a question by id, for the messages that the list doesn't have.
    said: BTreeMap<String, Said>,
    /// The messages that were asked for since the watch was opened.
    asked: BTreeSet<String>,
    /// Messages that the person has given up and that the list still has.
    given_up: BTreeSet<String>,
    /// Messages that the computer didn't take back when it was asked to.
    stays: BTreeSet<String>,
    /// Those that were given up and that the computer was already told to take back. The entry goes from the list when the chat's
    /// watch says so.
    taken_back: BTreeSet<String>,
    /// Those that the computer has let go of, although the list may still say for a moment that they wait.
    let_go: BTreeSet<String>,
    /// The person's messages that are still here and whose entries the list doesn't have any more.
    without_entry: BTreeSet<String>,
    /// The messages of other devices that the person deletes while they wait.
    others: Others,
    others_calls: Calls<()>,
    /// What the outbox was told of the chat last, since the watch was opened.
    told_take_back: Option<bool>,
    /// The words of those that couldn't be delivered and of which the list has only the beginning.
    pub rest: Rest,
    calls: Calls<For>,
    /// After a failure, not before this moment.
    again_at: Option<Millis>,
    pause: Pause,
}

/// The key of the row of a message, which its entry has, too.
pub(crate) fn key_of(id: &str) -> Key {
    thing::key(id, Kind::Person).into()
}

/// How a message stands by its entry.
pub(crate) fn stands(held: &Held, id: &str) -> Option<Shows> {
    if held.is_withdrawn(id) {
        return Some(Shows::TakenBack);
    }
    let entry = held.entry(id).filter(|entry| entry.kind == Kind::Person)?;
    Some(read(entry.state, &entry.content))
}

/// Whether the chat has something of the Fonso's own below the message with this id. What others have sent there isn't.
pub(crate) fn is_answered(held: &Held, id: &str) -> bool {
    let Some(place) = held.entry(id).map(|entry| &entry.place) else {
        return false;
    };
    let runs = held.runs(View::Full);
    let mut entries = runs.iter().flat_map(|run| run.entries.iter().rev());
    entries.any(|entry| {
        let is_own = matches!(
            entry.kind,
            Kind::Say | Kind::Passage | Kind::Thinking | Kind::Call
        );
        is_own && entry.place > *place
    })
}

fn read(state: State, content: &serde_json::Map<String, Value>) -> Shows {
    let state = serde_json::to_value(state).unwrap_or_default();
    Shows::read(state.as_str().unwrap_or("other"), content)
}

fn chat_offers_take_back(held: &Held) -> bool {
    let sender = held.chat().and_then(|chat| chat.content.get("sender"));
    sender.is_some_and(|sender| sender.get("takeBack") == Some(&true.into()))
}

fn others_stays(stays: chat_outbox::Stays) -> Stays {
    match stays {
        chat_outbox::Stays::HasArrived => Stays::HasArrived,
        chat_outbox::Stays::StillWaits => Stays::StillWaits,
        chat_outbox::Stays::CannotBe => Stays::CannotBe,
    }
}

/// What the outbox has to do with the rows after it has other messages.
pub(crate) struct NewOwn {
    pub rows: Vec<Arc<OwnRow>>,
    /// Rows that get another key, because the message has another id: the old one and the new one.
    pub renamed: Vec<(Key, Key)>,
}

impl Mine {
    /// A waiting entry may name a photo but has none of the dimensions the sender knows.
    pub fn sent_here(&self, message: &str) -> Option<alfonso_chat::list::thing::SentHere> {
        use alfonso_chat::list::thing::SentHere;
        use alfonso_chat::rows::items::{FilePicture, MessageFile};

        let own = self
            .messages
            .iter()
            .find(|own| own.message.id.as_str() == message)?;
        let files = own
            .files
            .iter()
            .enumerate()
            .map(|(index, file)| MessageFile {
                name: file.name.clone(),
                mime: file.mime.clone(),
                bytes: file.bytes,
                picture: file
                    .own
                    .as_ref()
                    .and(file.size)
                    .map(|_| FilePicture::Held(index)),
                width: file.size.map(|(width, _)| width),
                height: file.size.map(|(_, height)| height),
                stored_chat: None,
                sha256: None,
            })
            .collect();
        Some(SentHere {
            files,
            ..SentHere::default()
        })
    }

    /// The outbox has these messages for the chat now, all of them in their order.
    pub fn set(
        &mut self,
        messages: Vec<OwnMessage>,
        now: Now,
        zone: Zone,
        language: sentences::Language,
    ) -> NewOwn {
        let mut renamed = Vec::new();
        for old in &self.messages {
            let id = &old.message.id;
            if messages.iter().any(|new| new.message.id == *id) {
                continue;
            }
            let same = |new: &&OwnMessage| new.message.first_id == old.message.first_id;
            if let Some(new) = messages.iter().find(same) {
                renamed.push((self.row_of(&old.message), key_of(new.message.id.as_str())));
            }
            let is_deleted = old.message.taking_back == Some(TakingBack::Delete);
            if is_deleted || is_taken_back(&old.message) {
                self.let_go.insert(id.as_str().to_owned());
            }
            let has_gone_again = old.message.taking_back == Some(TakingBack::SendAgain)
                && messages.iter().any(|new| same(&new));
            if has_gone_again || is_taken_back(&old.message) {
                // The outbox has asked for it already. The list can still have the entry for a moment.
                self.taken_back.insert(id.as_str().to_owned());
            }
        }
        self.messages = messages;
        let is_there = |id: &String| {
            self.messages
                .iter()
                .any(|own| own.message.id.as_str() == id)
        };
        self.told.retain(|id, _| is_there(id));
        self.said.retain(|id, _| is_there(id));
        self.asked.retain(is_there);
        self.without_entry.retain(is_there);
        self.rows(renamed, now, zone, language)
    }

    /// The messages, as the outbox has them.
    pub fn messages(&self) -> impl Iterator<Item = &Message> {
        self.messages.iter().map(|own| &own.message)
    }

    /// The row of the message with this id, whether or not the outbox still has it.
    pub fn row_named(&self, id: &MessageId) -> Key {
        let message = self.messages().find(|its| its.id == *id);
        message.map_or_else(|| key_of(id.as_str()), |message| self.row_of(message))
    }

    /// The name of a message's row.
    fn name_of(&self, message: &Message) -> String {
        let id = message.id.as_str();
        // No service takes an id with this letter in it, so it's nobody else's.
        let more = if self.without_entry.contains(id) {
            "~"
        } else {
            ""
        };
        format!("{id}{more}")
    }

    fn row_of(&self, message: &Message) -> Key {
        key_of(&self.name_of(message))
    }

    /// Finds the messages whose entries the list has lost, although the outbox still has something to say about them. Their rows
    /// need another name. One whose entry is there after all goes on under its own.
    pub fn lose_their_entries(
        &mut self,
        held: &Held,
        now: Now,
        zone: Zone,
        language: sentences::Language,
    ) -> Option<NewOwn> {
        let mut renamed = Vec::new();
        for OwnMessage { message, .. } in &self.messages {
            let id = message.id.as_str();
            let has_entry = held.entry(id).is_some();
            let has_stopped = matches!(message.state, chat_outbox::State::Stopped { .. });
            // The words of one that has stopped are only here, whatever has become of its entry: it was withdrawn, or the computer has
            // made its list anew and doesn't know it any more. If the Fonso has the message, the outbox hears of it in the same moment.
            // The page can have drawn its entry the last time that the chat was here, so its own name isn't free even when this list
            // never had it.
            let is_known = message.taking_back.is_some() || has_stopped;
            let goes_without = self.without_entry.contains(id);
            if !has_entry && is_known && !goes_without || has_entry && goes_without {
                renamed.push((id.to_owned(), self.row_of(message)));
            }
        }
        if renamed.is_empty() {
            return None;
        }
        let renamed = renamed.into_iter().map(|(id, old)| {
            if self.without_entry.remove(&id) {
                (old, key_of(&id))
            } else {
                let new = key_of(&format!("{id}~"));
                self.without_entry.insert(id);
                (old, new)
            }
        });
        let renamed = renamed.collect();
        Some(self.rows(renamed, now, zone, language))
    }

    pub fn reword(&mut self, now: Now, zone: Zone, language: sentences::Language) -> NewOwn {
        self.rows(Vec::new(), now, zone, language)
    }

    fn rows(
        &mut self,
        renamed: Vec<(Key, Key)>,
        now: Now,
        zone: Zone,
        language: sentences::Language,
    ) -> NewOwn {
        let written = |message: &Message| written_at(message.written, now.real, zone, language);
        let unsent = self.messages.iter().map(|OwnMessage { message, .. }| {
            let (quote, text) = quoting(&message.text);
            let item = Item::User(User {
                id: String::new(),
                text,
                quote,
                changed_by: Vec::new(),
                about: None,
                photos: 0,
                files: Vec::new(),
                // Only so that the row can be told from one that the Fonso has. What it says comes from the outbox.
                sending: Some(Sending {
                    kind: SendingKind::Floating,
                    text: String::new(),
                    reason: None,
                    actions: Vec::new(),
                    press: None,
                    tip: None,
                }),
                time: written(message),
            });
            Unsent {
                id: self.name_of(message),
                item: Arc::new(item),
            }
        });
        self.unsent = unsent.collect();
        let rows = self.messages.iter().enumerate().map(|(nth, own)| {
            let OwnMessage { message, files, .. } = own;
            let next = self.messages.get(nth + 1).map(|next| &next.message);
            let has_no_choice = |message: &Message| message.offers == Offers::default();
            let waits_alike = next.is_some_and(|next| {
                next.state == message.state
                    && next.taking_back == message.taking_back
                    && has_no_choice(next)
                    && has_no_choice(message)
            });
            let (quote, text) = quoting(&message.text);
            Arc::new(OwnRow {
                written: message.written,
                key: self.row_of(message),
                says: Own {
                    id: message.id.clone(),
                    text,
                    quote,
                    files: files.clone(),
                    state: message.state.clone(),
                    refused_by: message.refused_by.clone(),
                    taking_back: message.taking_back,
                    shows_state: !waits_alike,
                    account_wait: None,
                    offers: message.offers,
                    offers_models: matches!(
                        message.state,
                        chat_outbox::State::Stopped {
                            why: chat_outbox::Why::ModelGone { .. },
                            ..
                        }
                    ),
                    time: written(message),
                },
            })
        });
        NewOwn {
            rows: rows.collect(),
            renamed,
        }
    }

    /// The person takes back a message of another device.
    pub fn takes_back(&mut self, id: &str, held: &Held, now: Millis) {
        match stands(held, id) {
            Some(Shows::Refused(_) | Shows::Unknown) => {
                self.given_up.insert(id.to_owned());
                self.stays.remove(id);
            }
            // The outbox does it for those that it has.
            Some(Shows::Waits { .. })
                if chat_offers_take_back(held)
                    && !self.others.is_refused()
                    && self
                        .messages
                        .iter()
                        .all(|own| own.message.id.as_str() != id) =>
            {
                self.others.takes_back(MessageId::new(id), now);
            }
            _ => {}
        }
    }

    /// What the person can delete of other devices, as long as the chat's computer is there.
    pub fn deletes(&self, held: Option<&Held>, is_sure: bool) -> Deletes {
        let wanted = self.others.rows();
        Deletes {
            is_offered: is_sure
                && !self.others.is_refused()
                && held.is_some_and(chat_offers_take_back),
            wanted: wanted
                .map(|(id, stays)| (key_of(id.as_str()), stays.map(others_stays)))
                .collect(),
        }
    }

    /// Whether messages that wait in the chat can be taken back, if the outbox has to hear it.
    pub fn news_of_the_chat(&mut self, held: &Held) -> Option<bool> {
        let offered = chat_offers_take_back(held);
        if self.told_take_back == Some(offered) {
            return None;
        }
        self.told_take_back = Some(offered);
        self.others.chat_says_anew();
        Some(offered)
    }

    /// The rows that nobody wants to see any more, although the list still has them. `settled` are the ids under which the outbox
    /// sends nothing any more, and `is_sure` says that the list is how the chat is now.
    pub fn hidden(
        &mut self,
        held: Option<&Held>,
        settled: &BTreeSet<String>,
        is_sure: bool,
    ) -> BTreeSet<Key> {
        let mut hidden = BTreeSet::new();
        if let Some(held) = held {
            self.finds_settled(held, settled);
            // A kept copy can be from before the refusal, and says that the message still waits.
            let old = settled.iter().filter(|_| !is_sure);
            let old =
                old.filter(|id| stands(held, id).is_some_and(|shows| shows != Shows::Arrived));
            hidden.extend(old.map(|id| key_of(id)));
            // Its answer can be faster than the watch.
            let waits = |id: &&String| matches!(stands(held, id), Some(Shows::Waits { .. }));
            hidden.extend(self.let_go.iter().filter(waits).map(|id| key_of(id)));
        }
        hidden.extend(self.given_up.iter().map(|id| key_of(id)));
        hidden
    }

    /// Finds the messages that the person has settled and that the computer still has as refused.
    fn finds_settled(&mut self, held: &Held, settled: &BTreeSet<String>) {
        for id in settled {
            let shows = stands(held, id);
            if matches!(shows, Some(Shows::Refused(_) | Shows::Unknown)) && !self.stays.contains(id)
            {
                self.given_up.insert(id.clone());
            }
        }
    }

    /// The chat's watch was opened anew, or the page shows another chat.
    pub fn is_opened(&mut self) {
        self.asked.clear();
        self.taken_back.clear();
        self.told_take_back = None;
        self.again_at = None;
        self.pause = Pause::default();
    }

    /// Another chat has nothing to do with what this one has said.
    pub fn forget_the_chat(&mut self, turn: &mut Turn) {
        self.calls.give_up(turn);
        self.told.clear();
        self.said.clear();
        self.let_go.clear();
        self.others_calls.give_up(turn);
        self.others = Others::default();
        self.rest.forget_the_chat(turn);
        self.is_opened();
    }

    /// What the outbox has to hear: how each message stands of which that is known, if it's news. `held` is what the computer
    /// itself has said.
    pub fn news(&mut self, held: &Held) -> Vec<(MessageId, Shows)> {
        let mut news = Vec::new();
        for own in &self.messages {
            let id = own.message.id.as_str();
            let shows = stands(held, id);
            if shows.is_some() {
                // What was said before that is old now, also when the list loses the entry again.
                self.said.remove(id);
            }
            let said = self.said.get(id).filter(|said| said.counts(held));
            let shows = shows.or_else(|| said.map(|said| said.shows.clone()));
            if let Some(shows) = shows
                && self.told.get(id) != Some(&shows)
            {
                self.told.insert(id.to_owned(), shows.clone());
                news.push((own.message.id.clone(), shows));
            }
        }
        news
    }

    /// Asks for the messages that have left the phone and that the list doesn't show, and has those taken back that were given
    /// up. `is_whole` says that the list is up to date at its end.
    pub fn ask(
        &mut self,
        held: &Held,
        is_whole: bool,
        settled: &BTreeSet<String>,
        at: &Address,
        turn: &mut Turn,
    ) {
        self.finds_settled(held, settled);
        self.ask_for_others(held, at, turn);
        // What the computer has taken back is settled.
        self.given_up.retain(|id| {
            matches!(
                stands(held, id),
                Some(Shows::Refused(_) | Shows::Unknown | Shows::Other)
            )
        });
        let now = turn.now.display;
        if !self.calls.is_empty() || self.again_at.is_some_and(|at| now < at) {
            return;
        }
        let of_chat =
            |ids: &[String]| json!({"harness": at.harness, "session": at.session, "ids": ids});
        let untold = self.given_up.difference(&self.taken_back);
        let ids: Vec<String> = untold.take(MOST).cloned().collect();
        if !ids.is_empty() {
            let (params, what) = (of_chat(&ids), (Service::Occipital, names::TAKE_BACK));
            self.calls
                .ask(For::TakesBack(ids), Some(at), what, params, None, turn);
            return;
        }
        if !is_whole {
            return;
        }
        let missing = self.messages.iter().filter(|own| {
            let id = own.message.id.as_str();
            // Also for one that went to the place where the Fonso was before. Nobody else can be asked about it any more.
            own.went_to.is_some() && !self.asked.contains(id) && stands(held, id).is_none()
        });
        let ids = missing.map(|own| own.message.id.as_str().to_owned());
        let ids: Vec<String> = ids.take(MOST).collect();
        if !ids.is_empty() {
            let (params, what) = (of_chat(&ids), (Service::Occipital, names::READ));
            self.asked.extend(ids.iter().cloned());
            self.calls
                .ask(For::Asks(ids), Some(at), what, params, None, turn);
        }
    }

    fn ask_for_others(&mut self, held: &Held, at: &Address, turn: &mut Turn) {
        let shows: BTreeMap<_, _> = self
            .others
            .rows()
            .filter_map(|(id, _)| Some((id.clone(), stands(held, id.as_str())?)))
            .collect();
        self.given_up.extend(
            self.others
                .list_shows(|id| shows.get(id))
                .into_iter()
                .map(|id| id.to_string()),
        );
        let Some((computer, _)) = turn.session(Some(at)) else {
            return;
        };
        let chat = chat_outbox::Address {
            computer: chat_outbox::ComputerId::new(computer.0.to_string()),
            harness: at.harness.clone(),
            session: at.session.clone(),
        };
        if let Some(call) = self.others.asks(&chat) {
            let params = serde_json::from_str(&call.params).expect("the shared rules write JSON");
            self.others_calls.ask(
                (),
                Some(at),
                (Service::Occipital, call.operation),
                params,
                None,
                turn,
            );
        }
    }

    fn others_ended(&mut self, outcome: Outcome, now: Millis) {
        // The chat's retry timers are on display time so they don't advance while the phone sleeps.
        self.let_go.extend(
            self.others
                .has_ended(&outcome, now)
                .into_iter()
                .map(|id| id.to_string()),
        );
    }

    /// Whether this was an answer to one of these questions.
    pub fn answer(
        &mut self,
        number: Number,
        result: &Result<Vec<u8>, Failure>,
        turn: &mut Turn,
    ) -> bool {
        if self.others_calls.answered(number, turn).is_some() {
            let outcome = match result {
                Ok(body) => std::str::from_utf8(body)
                    .map_or(Outcome::Unknown, |body| Outcome::Answered(body.to_owned())),
                Err(Failure::Refused { code, .. }) => Outcome::Refused {
                    code: code.clone(),
                    detail: None,
                },
                Err(_) => Outcome::Unknown,
            };
            self.others_ended(outcome, turn.now.display);
            return true;
        }
        if self.rest.answer(number, result, turn) {
            return true;
        }
        let Some(what) = self.calls.answered(number, turn) else {
            return false;
        };
        let answer = result.as_ref().ok();
        match (what, answer.map(|body| wire::answer(body))) {
            (For::Asks(_), Some(Ok(answer))) => {
                let (log, as_of) = (answer.log, answer.as_of);
                let said = |shows| Said {
                    shows,
                    log: log.clone(),
                    as_of,
                };
                for entry in &answer.entries {
                    let shows = match entry.state {
                        State::Withdrawn => Shows::TakenBack,
                        state => read(state, &entry.content),
                    };
                    self.said.insert(entry.id.clone(), said(shows));
                }
                for id in answer.never_seen {
                    self.said.insert(id, said(Shows::NeverSeen));
                }
                self.pause = Pause::default();
            }
            (For::TakesBack(ids), Some(_)) => {
                self.taken_back.extend(ids);
                self.pause = Pause::default();
            }
            (what, _) => self.failed(what, result.as_ref().err(), turn.now.display),
        }
        true
    }

    pub fn too_slow(&mut self, number: Number, turn: &mut Turn) -> bool {
        if self.others_calls.too_slow(number, turn).is_some() {
            self.others_ended(Outcome::Unknown, turn.now.display);
            return true;
        }
        if self.rest.too_slow(number, turn) {
            return true;
        }
        let what = self.calls.too_slow(number, turn);
        what.map(|what| self.failed(what, None, turn.now.display))
            .is_some()
    }

    pub fn did_not_run(&mut self, number: Number, turn: &mut Turn) -> bool {
        if self.others_calls.did_not_run(number).is_some() {
            self.others_ended(Outcome::DidNotRun(NotRun::NotReady), turn.now.display);
            return true;
        }
        if self.rest.did_not_run(number, turn) {
            return true;
        }
        let what = self.calls.did_not_run(number);
        what.map(|what| self.failed(what, None, turn.now.display))
            .is_some()
    }

    fn failed(&mut self, what: For, failure: Option<&Failure>, now: Millis) {
        match what {
            For::Asks(ids) => ids.iter().for_each(|id| _ = self.asked.remove(id)),
            // The computer has said no. The person sees the row again, and can try it once more.
            For::TakesBack(ids)
                if failure.is_some_and(|why| crate::asking::code(why).is_some()) =>
            {
                for id in ids {
                    self.given_up.remove(&id);
                    self.stays.insert(id);
                }
            }
            For::TakesBack(_) => {}
        }
        self.again_at = Some(now + self.pause.next());
    }

    /// The session with the chat's computer is over, or there is a new one.
    pub fn session(&mut self, turn: &mut Turn) {
        self.others_calls.give_up(turn);
        self.others.is_new_session();
        self.rest.session(turn);
        for what in self.calls.give_up(turn) {
            if let For::Asks(ids) = what {
                ids.iter().for_each(|id| _ = self.asked.remove(id));
            }
        }
        self.again_at = None;
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let others = [
            self.others.wake_at(),
            self.others_calls.wake_at(),
            self.rest.wake_at(),
        ];
        let others = others.into_iter().flatten();
        let calls = self.calls.wake_at().into_iter().chain(others);
        self.again_at.into_iter().chain(calls).min()
    }

    /// Says whether a row says something else now.
    pub fn tick(&mut self, turn: &mut Turn) -> bool {
        self.calls.tick(turn);
        self.again_at.take_if(|at| turn.now.display >= *at);
        self.rest.tick(turn);
        self.others_calls.tick(turn);
        self.others.tick(turn.now.display)
    }
}

/// Whether the list is up to date at the chat's end, so that a message that it lacks there isn't merely on its way.
pub(crate) fn is_whole(held: &Held) -> bool {
    held.resume(View::Full)
        .or_else(|| held.resume(View::Simple))
        .is_some()
}
