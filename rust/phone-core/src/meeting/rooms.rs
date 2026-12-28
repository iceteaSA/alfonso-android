//! The room that is shown: where it's watched, what is read of it, and what the outbox and the computer hear of it.
//!
//! Only the pages know which computer has the room, from which event on it has to be watched and what is missing. So they are
//! looked at each time something has happened, and the keeper hears when that is something new.
//!
//! | From | To | Rule | In |
//! |---|---|---|---|
//! | the page that is shown | keeper `Wanted` | the room, from the computer that the pages name. The keeper goes on for 15 seconds after the page was left, and so do the pages | [`wanted_room`](Meeting::wanted_room) |
//! | pages: another computer serves the room | keeper `Wanted` | the same once more | [`follow_the_room`](Meeting::follow_the_room) |
//! | pages: it needs another watch | keeper `WatchAnew` | once, until the keeper opens one | [`follow_the_room`](Meeting::follow_the_room) |
//! | pages: something is missing | keeper `MustRead` | once, until the keeper reads | [`follow_the_room`](Meeting::follow_the_room) |
//! | keeper `OpenWatch` | driver | from the last event that is held. If nobody knows from where, the keeper hears `NothingToWatch` | [`watch_room`](Meeting::watch_room) |
//! | keeper `Read` | driver | one question. While there's no watch, it's the question for what has come since | [`read_room`](Meeting::read_room) |
//! | driver: an answer | pages, then keeper | what the pages ask next is the next page of the same reading | [`room_answered`](Meeting::room_answered) |
//! | driver: a refusal because the answer is too large | the same | the next question is for fewer events | [`room_refused`](Meeting::room_refused) |
//! | pages: posts of the person that a room shows | the other half of the loop | for the outbox | [`listen`](Meeting::listen) |
//! | pages: how far the person has read | the other half of the loop | as something owed | [`listen`](Meeting::listen) |

use std::collections::HashMap;

use phone_link::{ComputerId, Event, Rank, ReadingId, Refusal, RoomNumber, Thing, Wanted, WatchId};
use phone_rooms::{Addresses, Ask, PostRow, RoomKind, RowKey, Ticket};
use phone_views::{
    ComputerKey, FonsoId, Input, Millis, Now, OnRoom, PostNear, RoomHears, RoomId, RoomSaid,
    UnreadKind,
};
use phone_wire::services::PREFRONTAL;
use phone_words::Named;

use super::{Meeting, OfAPage, Reading, Watch};
use crate::calls::Call;
use crate::driver::Order;
use crate::kotlin::{Note, View};

/// So many members of a room get a picture for the list of names. A room can have a thousand, and each picture takes a cheap phone a
/// moment. The others have the quiet circle.
const PICTURES: usize = 32;

/// What is remembered here between two calls.
#[derive(Default)]
pub(super) struct Rooms {
    /// The rooms by their numbers for the keeper. A number is never used for another one.
    rooms: Vec<RoomId>,
    /// From which computer the shown room was last wanted.
    wanted_from: Option<ComputerKey>,
    /// The keeper has heard that the room needs another watch. It may let the watch rest for a while, and hearing it again
    /// wouldn't change that.
    is_watch_owed: bool,
    /// The same for a reading.
    is_reading_owed: bool,
}

impl Rooms {
    fn number(&mut self, room: &RoomId) -> RoomNumber {
        let place = self.rooms.iter().position(|its| its == room);
        let place = place.unwrap_or_else(|| {
            self.rooms.push(room.clone());
            self.rooms.len() - 1
        });
        RoomNumber(u32::try_from(place).unwrap_or(u32::MAX))
    }

    /// The keeper may have forgotten what it has heard.
    pub fn say_it_again(&mut self) {
        self.is_watch_owed = false;
        self.is_reading_owed = false;
    }
}

fn call(ask: Ask) -> Call {
    Call {
        service: PREFRONTAL,
        operation: ask.operation,
        params: ask.params,
    }
}

impl Meeting {
    // What the person looks at

    /// The page that is shown is another one now.
    pub(super) fn show_room(&mut self, now: Now) {
        self.rooms.say_it_again();
        self.show(Input::ShownRoom(self.shown_room().cloned()), now);
    }

    fn shown_room(&self) -> Option<&RoomId> {
        match &self.view {
            View::Room(room) => Some(room),
            _ => None,
        }
    }

    /// The person has done something in this room. If another page is shown by now, they have gone on.
    pub fn on_room(&mut self, room: &RoomId, what: OnRoom, now: Now) {
        if self.shown_room() == Some(room) {
            self.input(Input::OnRoom(what), now);
        }
    }

    /// Whom these words would call in a room, and what kind of room it is.
    pub fn addresses_in(&self, room: &RoomId, text: &str) -> (Addresses, RoomKind) {
        self.views.addresses_in(room, text)
    }

    /// Those of these rows of the shown room that are posts, in the order of `keys`.
    pub fn posts_in<'a>(&'a self, room: &RoomId, keys: &'a [RowKey]) -> Vec<PostNear<'a>> {
        self.views.posts_in(room, keys)
    }

    pub fn post_for_copy(
        &self,
        room: &RoomId,
        seq: u64,
    ) -> Option<(&PostRow, HashMap<String, Named>)> {
        self.views.post_for_copy(room, seq)
    }

    pub fn sent_for_copy(
        &self,
        room: &RoomId,
        command: &chat_outbox::MessageId,
    ) -> Option<(&phone_words::Written, HashMap<String, Named>)> {
        self.views.sent_for_copy(room, command)
    }

    /// The paired computer whose machine has this id, only for where something is.
    pub fn computer_with_machine(&self, id: &str) -> Option<ComputerKey> {
        self.views.computer_with_machine(id)
    }

    /// Whether the computer whose machine has this id is paired, if that can be said.
    pub fn is_machine_paired(&self, id: &str) -> Option<bool> {
        self.views.is_machine_paired(id)
    }

    /// The computer that a room is read from.
    pub fn computer_of_room(&self, room: &RoomId) -> Option<&ComputerKey> {
        self.views.computer_of_room(room)
    }

    /// The number for a batch that belongs to the page of a room and that the pages don't make themselves.
    pub fn next_revision_of_a_room(&mut self) -> u64 {
        self.views.next_revision_of_a_room()
    }

    /// The Fonsos whose names the shown room offers behind an `@`, for whoever has their pictures made.
    pub fn named_in_the_room(&self) -> impl Iterator<Item = &FonsoId> {
        let room = self.shown_room();
        let fonsos = room.map(|room| self.views.fonsos_in(room));
        fonsos.into_iter().flatten().take(PICTURES)
    }

    // What the keeper hears

    /// The computer that the shown room is read from, and the room as the keeper knows it.
    fn room_and_computer(&mut self) -> Option<(ComputerId, Thing)> {
        let room = self.shown_room()?.clone();
        let key = self.views.computer_of_room(&room)?;
        let computer = self.find(key)?.id;
        Some((computer, Thing::Room(self.rooms.number(&room))))
    }

    pub(super) fn wanted_room(&mut self) -> Option<Wanted> {
        let on = self
            .shown_room()
            .and_then(|room| self.views.computer_of_room(room));
        self.rooms.wanted_from = on.cloned();
        let (computer, thing) = self.room_and_computer()?;
        Some(Wanted {
            computer,
            thing,
            rank: Rank::OnScreen,
        })
    }

    /// Tells the keeper what is new about the shown room. Says whether there was anything.
    pub(super) fn follow_the_room(&mut self) -> bool {
        let on = self
            .shown_room()
            .and_then(|room| self.views.computer_of_room(room));
        if on != self.rooms.wanted_from.as_ref() {
            self.rooms.say_it_again();
            self.want();
            return true;
        }
        // Before there's a keeper, nobody would hear it.
        let Some(room) = self.shown_room().filter(|_| self.is_linked()) else {
            return false;
        };
        let (needs_watch, needs_reading) = self.views.room_needs(room);
        let says_watch = needs_watch && !self.rooms.is_watch_owed;
        let says_read = needs_reading && !self.rooms.is_reading_owed;
        self.rooms.is_watch_owed = needs_watch;
        self.rooms.is_reading_owed = needs_reading;
        let Some((computer, thing)) = self.room_and_computer().filter(|_| says_watch || says_read)
        else {
            return false;
        };
        if says_watch {
            self.events.push_back(Event::WatchAnew(computer, thing));
        }
        if says_read {
            self.events.push_back(Event::MustRead(computer, thing));
        }
        true
    }

    /// The room with this number, if this computer is the one that it's read from.
    fn room_on(&self, number: RoomNumber, computer: &ComputerKey) -> Option<RoomId> {
        let room = self.rooms.rooms.get(number.0 as usize)?;
        (self.views.computer_of_room(room) == Some(computer)).then(|| room.clone())
    }

    pub(super) fn watch_room(
        &mut self,
        id: WatchId,
        (computer, thing): (ComputerId, Thing),
        number: RoomNumber,
        now: Now,
    ) {
        // The keeper may have forgotten everything since it was told, and then it opens its watches first.
        self.rooms.say_it_again();
        let Some((key, link, session)) = self.linked_computer(computer) else {
            return;
        };
        let room = self.room_on(number, &key);
        let ask = room.and_then(|room| Some((self.views.watch_room(&room)?, room)));
        let Some((ask, room)) = ask else {
            return self.events.push_back(Event::NothingToWatch(id));
        };
        let watch = Watch {
            computer: key,
            thing,
            link,
            opened_at: now.real,
            opened: now.steady,
            room: Some((room, ask.ticket)),
        };
        self.watches.insert(id, watch);
        self.order(Order::OpenWatch {
            watch: id,
            session,
            call: call(ask),
        });
    }

    pub(super) fn read_room(
        &mut self,
        id: ReadingId,
        (computer, thing): (ComputerId, Thing),
        number: RoomNumber,
        patience: Millis,
        now: Now,
    ) {
        let Some((key, link, session)) = self.linked_computer(computer) else {
            return;
        };
        let room = self.room_on(number, &key);
        let ask = room.and_then(|room| Some((self.views.read_room(&room)?, room)));
        let Some((ask, room)) = ask else {
            return self.events.push_back(Event::NothingToRead(id));
        };
        let reading = Reading {
            computer: key,
            thing,
            link,
            session,
            asked_at: now.real,
            asked: None,
            board: None,
            page: Some(OfAPage::Room(room, ask.ticket)),
            begun: now.steady,
            next: None,
            then: None,
            pairing: None,
        };
        self.readings.insert(id, reading);
        self.order(Order::Read {
            reading: id,
            session,
            calls: vec![call(ask)],
            patience,
        });
        // That it's coming is news for the page.
        self.show(Input::Tick, now);
    }

    // What the driver tells

    pub(super) fn room_hears(
        &mut self,
        computer: &ComputerKey,
        (room, ticket): (RoomId, Ticket),
        hears: RoomHears,
        now: Now,
    ) -> RoomSaid {
        let kind = match hears {
            RoomHears::Notice(_) => UnreadKind::Notice,
            _ => UnreadKind::Answer,
        };
        let input = Input::Room {
            room,
            ticket,
            hears,
        };
        let mut output = self.views.handle(input, now);
        let said = output.room.take().unwrap_or(RoomSaid::Taken);
        self.listen(output);
        if let RoomSaid::Unreadable(reason) = &said {
            (self.record)(Note::UnreadableRoom {
                computer: computer.clone(),
                kind,
                reason: reason.clone(),
            });
        }
        said
    }

    pub(super) fn room_noticed(
        &mut self,
        id: WatchId,
        computer: &ComputerKey,
        its: (RoomId, Ticket),
        body: Vec<u8>,
        now: Now,
    ) {
        let event = match self.room_hears(computer, its, RoomHears::Notice(body), now) {
            RoomSaid::Taken => Event::Notice(id),
            RoomSaid::Unreadable(_) => Event::UnreadableNotice(id),
        };
        self.tell(event, now);
    }

    /// A watch is over by itself, was closed, or its session has ended.
    pub(super) fn room_watch_is_over(&mut self, watch: &Watch, now: Now) {
        if let Some(its) = watch.room.clone() {
            self.room_hears(&watch.computer, its, RoomHears::WatchOver, now);
        }
    }

    pub(super) fn room_answered(
        &mut self,
        id: ReadingId,
        reading: Reading,
        its: (RoomId, Ticket),
        bodies: Vec<Vec<u8>>,
        now: Now,
    ) {
        // Nobody can read an answer without a body, and that is what becomes of it.
        let body = bodies.into_iter().next().unwrap_or_default();
        let room = its.0.clone();
        let event = match self.room_hears(&reading.computer, its, RoomHears::Answer(body), now) {
            RoomSaid::Taken => self.reads_on(id, reading, room),
            RoomSaid::Unreadable(_) => Event::Failed(id),
        };
        self.tell(event, now);
    }

    /// What the room needs next is another page of the same reading.
    fn reads_on(&mut self, id: ReadingId, mut reading: Reading, room: RoomId) -> Event {
        // Another computer may serve it by now, and that one is asked by a reading of its own.
        let is_here = self.views.computer_of_room(&room) == Some(&reading.computer);
        let ask = is_here.then(|| self.views.read_room_on(&room)).flatten();
        let Some(ask) = ask else {
            return Event::Answered(id);
        };
        reading.page = Some(OfAPage::Room(room, ask.ticket));
        reading.then = Some(call(ask));
        self.readings.insert(id, reading);
        Event::AnsweredInPart(id)
    }

    pub(super) fn room_refused(
        &mut self,
        id: ReadingId,
        reading: Reading,
        its: (RoomId, Ticket),
        refusal: Refusal,
        now: Now,
    ) {
        let room = its.0.clone();
        let hears = match refusal {
            Refusal::TooLarge => RoomHears::TooLarge,
            Refusal::NotAllowed => RoomHears::NotOffered,
            Refusal::Updating | Refusal::Restoring | Refusal::NotUnderstood | Refusal::NotNow => {
                RoomHears::Failed
            }
        };
        self.room_hears(&reading.computer, its, hears, now);
        let event = if refusal == Refusal::TooLarge {
            self.reads_on(id, reading, room)
        } else {
            Event::Refused(id, refusal)
        };
        self.tell(event, now);
    }
}
