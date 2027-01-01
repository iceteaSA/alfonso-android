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
//! Row keys, text and files stay with the page; chat-own reconciles the outbox with the computer's list.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use alfonso_chat::clock::{Zone, written_at};
use alfonso_chat::list::shared::{Held, Kind, View};
use alfonso_chat::list::shown::Unsent;
use alfonso_chat::list::thing;
use alfonso_chat::rows::items::{Item, Sending, SendingKind, User};
use alfonso_chat::words::quoting;
use chat_outbox::{ForNow, Message, MessageId, NotRun, Outcome, Shows, State, WaitsFor, Why};
use chat_own::{CallNumber, Heard, List, Renamed};
use phone_causes::outbox::{MessageLook, Words};

use crate::asking::Calls;
use crate::events::{Address, Failure, Millis, Now, Number, OwnMessage, Service};
use crate::rest::Rest;
use crate::rows::{Deletes, Key, Own, OwnRow, ProgramCard, Stays};
use crate::turn::Turn;

/// The person's own messages for one page.
#[derive(Default)]
pub(crate) struct Mine {
    messages: Vec<OwnMessage>,
    /// For the shared chat list, in outbox order.
    pub unsent: Vec<Unsent>,
    rules: Option<chat_own::Own>,
    /// Which row names were last handed to the list. Renames carry the row across a change of name.
    without_entry: BTreeSet<MessageId>,
    /// The watch may already be drawing a replacement that the outbox has not confirmed yet.
    shown_under: BTreeMap<MessageId, MessageId>,
    /// The rest of the words that the list cut short.
    pub rest: Rest,
    calls: Calls<CallNumber>,
}

/// The key of the row of a message, which its entry has, too.
pub(crate) fn key_of(id: &str) -> Key {
    thing::key(id, Kind::Person).into()
}

/// How a message stands by its entry.
pub(crate) fn stands(held: &Held, id: &str) -> Option<Shows> {
    held.shows(&MessageId::new(id))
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

        let own = self.messages.iter().find(|own| {
            self.shown_under
                .get(&own.message.id)
                .unwrap_or(&own.message.id)
                .as_str()
                == message
        })?;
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
        settled: &[MessageId],
        held: Option<&Held>,
        now: Now,
        zone: Zone,
        words: &Words,
    ) -> NewOwn {
        let changes = self.rules.as_mut().map_or_else(Vec::new, |rules| {
            let snapshot: Vec<_> = messages.iter().map(|own| own.message.clone()).collect();
            rules.outbox_has(&snapshot, settled, held)
        });
        let previous = std::mem::replace(&mut self.messages, messages);
        let renamed = self.update_keys(
            previous.iter().map(|own| &own.message.id),
            changes,
            held.is_some(),
        );
        self.rows(renamed, now, zone, words)
    }

    pub fn settled(&mut self, settled: &[MessageId], held: Option<&Held>) {
        if let Some(rules) = &mut self.rules {
            let snapshot: Vec<_> = self
                .messages
                .iter()
                .map(|own| own.message.clone())
                .collect();
            rules.outbox_has(&snapshot, settled, held);
        }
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

    fn name_of(&self, message: &Message) -> String {
        name_of(&message.id, &self.without_entry, &self.shown_under)
    }

    fn row_of(&self, message: &Message) -> Key {
        key_of(&self.name_of(message))
    }

    fn update_keys<'a>(
        &mut self,
        previous: impl Iterator<Item = &'a MessageId>,
        changes: Vec<Renamed>,
        is_live: bool,
    ) -> Vec<(Key, Key)> {
        let current: BTreeSet<_> = self.messages.iter().map(|own| &own.message.id).collect();
        let without_entry = current
            .iter()
            .copied()
            .filter(|id| {
                // When a Fonso changes computers, the old list is still drawn while the new computer opens the watch.
                // Keep the row's old name until the new list says whether the entry is there.
                (!is_live && self.without_entry.contains(*id))
                    || self
                        .rules
                        .as_ref()
                        .is_some_and(|rules| rules.without_entry(id))
            })
            .cloned()
            .collect();
        let shown_under = current
            .iter()
            .copied()
            .filter_map(|id| {
                let new = if is_live {
                    self.rules.as_ref()?.shown_under(id)
                } else {
                    self.shown_under.get(id)
                }?;
                Some((id.clone(), new.clone()))
            })
            .collect();
        let changes: BTreeMap<_, _> = changes.iter().map(|it| (&it.from, &it.to)).collect();
        let renamed = previous
            .filter_map(|old| {
                let new = changes.get(old).copied().unwrap_or(old);
                if !current.contains(new) {
                    return None;
                }
                let from = name_of(old, &self.without_entry, &self.shown_under);
                let to = name_of(new, &without_entry, &shown_under);
                (from != to).then(|| (key_of(&from), key_of(&to)))
            })
            .collect();
        self.without_entry = without_entry;
        self.shown_under = shown_under;
        renamed
    }

    pub fn renamed(&mut self, now: Now, zone: Zone, words: &Words) -> Option<NewOwn> {
        let changed = self.messages().any(|message| {
            let id = &message.id;
            let was = self.without_entry.contains(id);
            let is = self
                .rules
                .as_ref()
                .is_some_and(|rules| rules.without_entry(id));
            was != is
                || self.shown_under.get(id)
                    != self.rules.as_ref().and_then(|rules| rules.shown_under(id))
        });
        if !changed {
            return None;
        }
        let ids: Vec<_> = self.messages().map(|message| message.id.clone()).collect();
        let renamed = self.update_keys(ids.iter(), Vec::new(), true);
        (!renamed.is_empty()).then(|| self.rows(renamed, now, zone, words))
    }

    pub fn reword(&mut self, now: Now, zone: Zone, words: &Words) -> NewOwn {
        self.rows(Vec::new(), now, zone, words)
    }

    fn rows(&mut self, renamed: Vec<(Key, Key)>, now: Now, zone: Zone, words: &Words) -> NewOwn {
        let written =
            |message: &Message| written_at(message.written, now.real, zone, words.language);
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
        let mut standing = self
            .messages
            .iter()
            .map(|own| words.show(&own.message, None))
            .peekable();
        let rows = self.messages.iter().enumerate().filter_map(|(nth, own)| {
            let OwnMessage { message, files, .. } = own;
            let here = standing.next()?;
            let next = self.messages.get(nth + 1).map(|next| &next.message);
            let waits_alike = next.zip(standing.peek()).is_some_and(|(next, there)| {
                here.stands != MessageLook::Stopped
                    && here.stands == there.stands
                    && here.says == there.says
                    && message.state.account_reset_at_ms() == next.state.account_reset_at_ms()
                    && next.taking_back == message.taking_back
                    && here.buttons.is_empty()
                    && there.buttons.is_empty()
            });
            let help_on = here
                .says
                .as_ref()
                .and_then(|it| it.helps.as_ref())
                .and_then(|_| words.help_on(message))
                .cloned();
            let (quote, text) = quoting(&message.text);
            let (why, since) = match &message.state {
                State::Stopped { why, since, .. } => (Some(why), *since),
                _ => (None, 0),
            };
            let program_card = match (why, &message.refused_by) {
                (Some(Why::NoProgram { harness, is_broken }), Some(at)) => Some(ProgramCard {
                    computer: at.computer.clone(),
                    program: harness.clone(),
                    harness: at.harness.clone(),
                    is_broken: *is_broken,
                    since,
                }),
                _ => None,
            };
            let (shows_wait_strip, shows_wait_summary) = match &message.state {
                State::Waiting {
                    what: WaitsFor::Refusal { by, .. },
                    may_have_arrived,
                    ..
                } => (
                    matches!(
                        by,
                        ForNow::VaultNotOpen | ForNow::Restoring { .. } | ForNow::ReplyPaused(_)
                    ),
                    !may_have_arrived
                        && (*by == ForNow::AccountLimit
                            || message.state.account_reset_at_ms().is_some()),
                ),
                State::Taken { awaits: Some(it) } => (
                    it.without_end.is_some(),
                    it.without_end.is_none()
                        && it.party == "runner"
                        && matches!(
                            it.reason.as_str(),
                            "account_limit" | "spend_check" | "spending_unsettled"
                        ),
                ),
                _ => (false, false),
            };
            Some(Arc::new(OwnRow {
                written: message.written,
                key: self.row_of(message),
                says: Own {
                    id: message.id.clone(),
                    text,
                    quote,
                    files: files.clone(),
                    standing: here,
                    state: message.state.clone(),
                    help_on,
                    program_card,
                    taking_back: message.taking_back,
                    shows_state: !waits_alike,
                    account_wait: None,
                    shows_wait_strip,
                    shows_wait_summary,
                    take_back_first: matches!(message.state, State::Taken { .. }),
                    finish_edit: why == Some(&Why::TakenBack)
                        && message.taking_back.is_none()
                        && message.offers.edit,
                    edit_first: matches!(why, Some(Why::RequestTooLong(_))),
                    warn_two_copies: why == Some(&Why::MayHaveArrived) && message.offers.send_again,
                    offers_models: matches!(why, Some(Why::ModelGone { .. })),
                    time: written(message),
                },
            }))
        });
        NewOwn {
            rows: rows.collect(),
            renamed,
        }
    }

    pub fn takes_back(&mut self, id: &str, held: &Held, now: Millis) {
        if let Some(rules) = &mut self.rules {
            rules.deletes_other(&MessageId::new(id), held, now);
        }
    }

    pub fn hidden(&self, held: Option<&Held>, is_sure: bool) -> BTreeSet<Key> {
        self.rules.as_ref().map_or_else(BTreeSet::new, |rules| {
            rules
                .hidden(held, is_sure)
                .into_iter()
                .map(|id| key_of(id.as_str()))
                .collect()
        })
    }

    pub fn deletes(&self, held: Option<&Held>, is_sure: bool) -> Deletes {
        let deletes = self
            .rules
            .as_ref()
            .map_or_else(chat_own::Deletes::default, |rules| {
                rules.deletes(held, is_sure)
            });
        Deletes {
            is_offered: deletes.is_offered,
            wanted: deletes
                .wanted
                .into_iter()
                .map(|(id, stays)| (key_of(id.as_str()), stays.map(others_stays)))
                .collect(),
        }
    }

    pub fn is_opened(&mut self) {
        if let Some(rules) = &mut self.rules {
            rules.is_opened();
        }
    }

    pub fn forget_the_chat(&mut self, turn: &mut Turn) {
        self.calls.give_up(turn);
        self.rules = None;
        self.rest.forget_the_chat(turn);
    }

    pub fn changes_chat(&mut self, at: Option<&Address>, settled: &[MessageId], turn: &mut Turn) {
        self.forget_the_chat(turn);
        self.rules = at.and_then(|at| {
            Some(chat_own::Own::new(chat_outbox::Address {
                computer: chat_outbox::ComputerId::new(at.computer?.0.to_string()),
                harness: at.harness.clone(),
                session: at.session.clone(),
            }))
        });
        self.settled(settled, None);
    }

    pub fn set_retry_pairs(&mut self, ids: BTreeMap<MessageId, MessageId>) {
        if let Some(rules) = &mut self.rules {
            rules.set_retry_pairs(ids);
        }
    }

    pub fn read_retry(&mut self, previous: MessageId, replacement: MessageId) {
        if let Some(rules) = &mut self.rules {
            rules.read_retry(previous, replacement);
        }
    }

    pub fn list_shows(&mut self, held: &Held) -> Heard {
        self.rules
            .as_mut()
            .map_or_else(Heard::default, |rules| rules.list_shows(held))
    }

    pub fn ask(&mut self, held: &Held, at: &Address, turn: &mut Turn) {
        if turn.session(Some(at)).is_none() {
            return;
        }
        if let Some(rules) = &mut self.rules {
            for call in rules.asks(held, turn.now.steady) {
                let params =
                    serde_json::from_str(&call.params).expect("the shared rules write JSON");
                self.calls.ask(
                    call.number,
                    Some(at),
                    (Service::Occipital, call.operation),
                    params,
                    None,
                    turn,
                );
            }
        }
    }

    pub fn answer(
        &mut self,
        number: Number,
        result: &Result<Vec<u8>, Failure>,
        turn: &mut Turn,
    ) -> bool {
        if let Some(call) = self.calls.answered(number, turn) {
            let outcome = match result {
                Ok(body) => std::str::from_utf8(body)
                    .map_or(Outcome::Unknown, |body| Outcome::Answered(body.to_owned())),
                Err(Failure::Refused { code, .. }) => Outcome::Refused {
                    code: code.clone(),
                    detail: None,
                },
                Err(_) => Outcome::Unknown,
            };
            self.ended(call, &outcome, turn);
            return true;
        }
        self.rest.answer(number, result, turn)
    }

    pub fn too_slow(&mut self, number: Number, turn: &mut Turn) -> bool {
        if let Some(call) = self.calls.too_slow(number, turn) {
            self.ended(call, &Outcome::Unknown, turn);
            return true;
        }
        self.rest.too_slow(number, turn)
    }

    pub fn did_not_run(&mut self, number: Number, turn: &mut Turn) -> bool {
        if let Some(call) = self.calls.did_not_run(number) {
            self.ended(call, &Outcome::DidNotRun(NotRun::NotReady), turn);
            return true;
        }
        self.rest.did_not_run(number, turn)
    }

    fn ended(&mut self, call: CallNumber, outcome: &Outcome, turn: &Turn) {
        if let Some(rules) = &mut self.rules {
            rules.has_ended(call, outcome, turn.now.steady);
        }
    }

    pub fn session(&mut self, turn: &mut Turn) {
        self.calls.give_up(turn);
        if let Some(rules) = &mut self.rules {
            rules.is_new_session();
        }
        self.rest.session(turn);
    }

    pub fn wake_at(&self, ahead: Millis) -> Option<Millis> {
        let rules = self.rules.as_ref().and_then(chat_own::Own::wake_at);
        let rules = rules.map(|at| at.saturating_sub(ahead));
        rules
            .into_iter()
            .chain(self.calls.wake_at())
            .chain(self.rest.wake_at())
            .min()
    }

    pub fn tick(&mut self, turn: &mut Turn) -> bool {
        self.calls.tick(turn);
        self.rest.tick(turn);
        self.rules
            .as_mut()
            .is_some_and(|rules| rules.tick(turn.now.steady))
    }
}

fn name_of(
    id: &MessageId,
    without_entry: &BTreeSet<MessageId>,
    shown_under: &BTreeMap<MessageId, MessageId>,
) -> String {
    if let Some(new) = shown_under.get(id) {
        return new.as_str().to_owned();
    }
    // The service never accepts a tilde in an id, so this cannot name another entry.
    if without_entry.contains(id) {
        format!("{id}~")
    } else {
        id.as_str().to_owned()
    }
}
