//! One room: what is held of it, what is missing, and what has to be asked for next.

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::Arc,
};

use phone_merge::{ComputerKey, FonsoId, Millis, RoomId};
use serde::Serialize;

use crate::{
    answer::{Answer, Notice, Sent, Standing},
    event::{Address, By, Event, What},
    facts::{About, Fault, HubTrouble, RoomFacts, RoomKind, RoomState},
    json::Unexpected,
    kept::{self, Kept},
    open::RoomPending,
    roster::Roster,
    rows::{RowKey, WrittenIn},
    spans::Spans,
    written::Posts,
};

/// The most events of one page, in a reading and in a notice. A hundred posts are 100 to 250 KB, which is too much at once
/// for a slow connection.
const PAGE: u64 = 50;

/// If more than this is missing at the end, the phone doesn't read it all. It begins anew at the newest page and leaves a gap.
const TOO_FAR: u64 = 300;

/// A page of older posts with fewer posts than this is followed by the next one at once: somebody who has scrolled up for
/// it would see nearly nothing.
const FEW: usize = 10;

/// How many events before a post are read with it when it's fetched for a tap, so that it doesn't stand there alone.
const BEFORE_A_GOAL: u64 = 10;

/// Posts of one author stand together while no more than this lies between them.
const TOGETHER: u64 = 10 * 60 * 1_000;

/// So often a room begins anew because its computer contradicts itself. Then it goes on with what it has. Without a limit,
/// a computer that is broken for good would be asked as fast as it answers.
const NEW_BEGINNINGS: u8 = 3;

/// Names one question to a computer, so that its answer isn't taken for that of another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Ticket {
    opening: u64,
    number: u64,
}

/// A call to a computer, ready to be sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    /// Goes back to the room with whatever comes of it.
    pub ticket: Ticket,
    /// The computer.
    pub computer: ComputerKey,
    /// The operation of the service `prefrontal`.
    pub operation: &'static str,
    /// The parameters: the text of a JSON object.
    pub params: String,
}

/// What the list of rooms says about a room at the moment when it's opened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InList {
    /// [`phone_merge::RoomRow::head_seq`]. 0 if the computer doesn't say.
    pub head: u64,
    /// How many posts the person hasn't read, as the list shows it: the first number of
    /// [`Reads::numbers`](crate::Reads::numbers).
    pub unread: Option<u64>,
}

/// Where a tap on something that another post names leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Way {
    /// To this row.
    Here(RowKey),
    /// The phone hasn't read this part of the room yet. Ask again when the page has changed.
    Coming,
    /// Nowhere: there is no such post, or nobody can say where.
    Gone,
}

/// How far the person has read, from [`Room::read_to`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadTo {
    /// The room.
    pub(crate) room: RoomId,
    /// The computer that it's read from, which hears of it.
    pub(crate) computer: ComputerKey,
    pub(crate) through: u64,
    /// Where the room ends, as its computer says.
    pub(crate) head: Option<u64>,
    /// The unread posts behind it and how many of them name the person, if everything there is held.
    pub(crate) left: Option<(u64, u64)>,
}

/// One room while it's open, on one computer at a time. It has no connection, clock, thread or file.
///
/// See the [crate](crate) for how a caller works with it.
#[derive(Debug)]
pub struct Room {
    opening: u64,
    pub(crate) room: RoomId,
    pub(crate) computer: ComputerKey,
    /// Counts the questions, so that each has a ticket of its own.
    asked: u64,

    pub(crate) events: BTreeMap<u64, Held>,
    pub(crate) spans: Spans,
    /// Under which number an event is held.
    ids: HashMap<Arc<str>, u64>,
    /// The person's commands whose posts are held. Each is the key of one row.
    sent: HashSet<Arc<str>>,
    /// The agreements to each post, by their numbers. The post may not be here yet.
    pub(crate) agreed: BTreeMap<u64, Vec<u64>>,

    pub(crate) about: About,
    pub(crate) roster: Roster,
    /// The members are all that there are.
    pub(crate) has_roster: bool,
    pub(crate) can_post: Option<bool>,
    pub(crate) hub: Option<HubTrouble>,
    /// The person's changes of the room that wait or were refused, as its computer said last.
    pub(crate) pending: Arc<[RoomPending]>,
    /// The computer has answered since the room was opened.
    pub(crate) was_read: bool,

    /// The highest number that this computer itself has named, once it or its list has named one.
    pub(crate) told: Option<u64>,
    /// The computer may have another log than the one that the held events come from. While that is so, only its own answers
    /// say how far it goes: the list may be old, and then it would seem to have none of the held events.
    pub(crate) is_in_doubt: bool,
    beginnings: u8,

    /// Up to here the watch has nothing more to bring: everything before is held, or is a gap that others fill. `None`
    /// until it's known where the room ends.
    cursor: Option<u64>,
    watch: Option<Ticket>,
    reading: Option<Reading>,
    /// What is read next, the first one first.
    pub(crate) wishes: Vec<Wish>,
    /// The members have to be read anew.
    pub(crate) look: bool,
    /// The highest mark of [`look_again`](Self::look_again), and the one of the last answer that was asked for after it.
    pub(crate) wants_mark: u64,
    pub(crate) looked: u64,
    /// How the list of its computer has shown it last. Only another word there is news.
    listed: Option<(RoomState, Option<Fault>)>,
    /// Authors whom the members don't name, although they were read anew for them.
    looked_for: HashSet<Address>,
    /// A notice couldn't be read, so what it brought has to be.
    catch_up: bool,
    /// The most events to ask for. Smaller than a page after an answer that was too large.
    limit: u64,

    /// Until the first unread post is found: the newest number when the room was opened, and how many were unread.
    unread: Option<(u64, u64)>,
    /// The line "New" stands above this event.
    pub(crate) new_above: Option<u64>,
    /// The posts as they are drawn.
    pub(crate) posts: Posts,
}

/// An event with what was decided about its row when it came. It's never decided again: a row that has once been shown must
/// not change its height because others have come above it.
#[derive(Clone, Debug)]
pub(crate) struct Held {
    pub event: Event,
    /// It doesn't go on with the row before it: it has a head of its own, or begins a new line.
    pub begins: bool,
    /// It names the post that it answers.
    pub names_answered: bool,
    /// Its row is known by the person's command.
    pub is_known_by_command: bool,
}

impl Held {
    pub(crate) fn key(&self) -> RowKey {
        let command = self.event.post().and_then(|post| post.send_id.as_ref());
        match command.filter(|_| self.is_known_by_command) {
            Some(command) => RowKey::Sent(command.clone()),
            None => RowKey::Event(self.event.seq),
        }
    }
}

/// A question that is out.
#[derive(Clone, Copy, Debug)]
struct Reading {
    ticket: Ticket,
    why: Why,
    after: u64,
    limit: u64,
    /// [`Room::told`] when it was asked. A notice can overtake the answer.
    told: u64,
    looks: bool,
    /// [`Room::wants_mark`] when it was asked.
    mark: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Why {
    /// To learn where the room ends. Nothing else of the answer is used: its one event is the room's oldest.
    Head,
    /// To see whether the computer has the held event of this number.
    Compare(u64),
    /// For the events.
    Events,
}

/// Numbers that have to be read: those after the first one, up to and with the second one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wish {
    pub after: u64,
    pub through: u64,
    /// The person wants to see what is older than this event, so more of it is read if it's only a few posts.
    older_than: Option<u64>,
}

/// The held events and the ones that came don't come from the same log.
struct AnotherLog;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Params<'a> {
    room_id: &'a str,
    since_seq: u64,
    limit: u64,
}

impl Room {
    /// Opens a room.
    ///
    /// `opening` has to be another number for each opening while the app runs. `kept` is what [`to_file`](Self::to_file)
    /// gave the last time; if it can't be read, it's as if there were none. `list` is what the list says now.
    pub fn open(
        opening: u64,
        room: RoomId,
        computer: ComputerKey,
        kept: Option<&[u8]>,
        list: InList,
    ) -> Self {
        let told = (list.head > 0).then_some(list.head);
        let mut this = Self {
            opening,
            room,
            computer,
            asked: 0,
            events: BTreeMap::new(),
            spans: Spans::default(),
            ids: HashMap::new(),
            sent: HashSet::new(),
            agreed: BTreeMap::new(),
            about: About::default(),
            roster: Roster::default(),
            has_roster: false,
            can_post: None,
            hub: None,
            pending: Arc::new([]),
            was_read: false,
            told,
            is_in_doubt: false,
            beginnings: 0,
            cursor: None,
            watch: None,
            reading: None,
            wishes: Vec::new(),
            look: false,
            wants_mark: 0,
            looked: 0,
            listed: None,
            looked_for: HashSet::new(),
            catch_up: false,
            limit: PAGE,
            unread: told.zip(list.unread.filter(|unread| *unread > 0)),
            new_above: None,
            posts: Posts::default(),
        };
        if let Some(kept) = kept.and_then(|kept| kept::read(kept, &this.room)) {
            this.take_in(kept);
        }
        if !this.is_in_doubt
            && let Some(head) = told
        {
            this.plan(head);
        }
        this
    }

    fn take_in(&mut self, kept: Kept) {
        self.about = kept.about;
        self.can_post = kept.can_post;
        self.has_roster = kept.has_all_members;
        self.roster = Roster::new(kept.members);
        let newest = kept.through;
        // Two events under one number can't come out of a file: it was checked.
        let _ = self.insert(kept.after, newest, kept.events);
        // An old list, a log that was begun anew and another computer all look the same here. One question tells.
        if kept.computer != self.computer.as_str() || self.told.is_none_or(|head| head < newest) {
            self.doubt();
        }
    }

    /// Asks the computer whether its log is the one that is held, if something is.
    fn doubt(&mut self) {
        self.is_in_doubt = !self.spans.is_empty();
        if self.is_in_doubt {
            self.told = None;
        }
    }

    /// The room.
    pub fn id(&self) -> &RoomId {
        &self.room
    }

    /// The Fonsos in the room, as its computer has named them last.
    pub fn fonsos(&self) -> impl Iterator<Item = &FonsoId> {
        let members = self.roster.members.iter();
        members.filter_map(|member| member.address.fonso.as_ref())
    }

    /// Where the author of the post with this number has written it, if the post says so.
    pub fn written_in(&self, seq: u64) -> Option<WrittenIn<'_>> {
        let event = &self.events.get(&seq)?.event;
        let By::Member(author) = &event.by else {
            return None;
        };
        Some(WrittenIn {
            machine: event.machine.as_deref()?,
            harness: &author.harness,
            session: &author.session,
        })
    }

    /// What kind of room it is, as far as it was read.
    pub fn kind(&self) -> RoomKind {
        self.about.kind
    }

    /// Whether anybody beside the person is a member, as far as it was read.
    pub fn has_others(&self) -> bool {
        let mut members = self.roster.members.iter();
        members.any(|member| !member.address.is_the_persons())
    }

    /// The computer that it's read from now, and that gets the person's posts.
    pub fn computer(&self) -> &ComputerKey {
        &self.computer
    }

    /// Another computer serves the room from now on. The rows stay, and answers of the one before land nowhere.
    ///
    /// `head` is what its row in the list says, or 0.
    pub fn taken_over(&mut self, computer: ComputerKey, head: u64) {
        if computer == self.computer {
            return;
        }
        self.look |= self.reading.is_some_and(|reading| reading.looks);
        self.computer = computer;
        self.reading = None;
        self.watch = None;
        self.cursor = None;
        self.catch_up = false;
        self.hub = None;
        // What the one before had, it has alone.
        self.pending = Arc::new([]);
        self.listed = None;
        self.beginnings = 0;
        self.told = (head > 0).then_some(head);
        self.doubt();
        if !self.is_in_doubt
            && let Some(head) = self.told
        {
            self.plan(head);
        }
    }

    /// The list says how far the room goes now. Call it before a watch is opened anew, for example when the app has been
    /// away. While a watch is open it knows better, and this does nothing.
    pub fn list_says(&mut self, head: u64) {
        if head == 0 || self.is_in_doubt || self.watch.is_some() {
            return;
        }
        let Some(cursor) = self.cursor else {
            return self.plan(head);
        };
        if self.told.is_some_and(|told| head < told) {
            self.doubt();
        } else {
            self.told = Some(head);
            let known = self.spans.known_from(cursor);
            self.look |= known < head;
            if head.saturating_sub(known) > TOO_FAR {
                self.plan(head);
            }
        }
    }

    /// The row of the room in the list of its own computer, whenever that list is a new one. When a room has ended or was repaired, no
    /// event of the watch has to say it, and the members' part of the page would stay as it was.
    pub fn row_says(&mut self, row: &RoomFacts) {
        if self.about == About::default() {
            // Nobody has read the room yet, and its first reading says it.
            return;
        }
        let its = (row.about.state, row.about.fault);
        let is_news = self.listed.replace(its) != Some(its);
        self.look |= is_news && its != (self.about.state, self.about.fault);
    }

    /// The watch that has to be opened now, instead of the one before. `None` while that one is still right, or while
    /// nobody knows from where to watch.
    pub fn watch(&mut self) -> Option<Ask> {
        if self.watch.is_some() || self.is_in_doubt || self.catch_up {
            return None;
        }
        let cursor = self.cursor?;
        let after = self.advanced(cursor);
        self.cursor = Some(after);
        let ask = self.ask("rooms.posts_watch", after, PAGE);
        self.watch = Some(ask.ticket);
        Some(ask)
    }

    /// Whether [`watch`](Self::watch) would give one now. It only looks.
    pub fn needs_watch(&self) -> bool {
        self.watch.is_none() && !self.is_in_doubt && !self.catch_up && self.cursor.is_some()
    }

    /// Whether [`next_read`](Self::next_read) would give a question now. It only looks.
    pub fn needs_reading(&self) -> bool {
        if self.reading.is_some() {
            return false;
        }
        let told = self.told.unwrap_or(0);
        let is_open = |wish: &Wish| {
            let after = self.spans.known_from(wish.after);
            after < wish.through && after < told
        };
        self.is_in_doubt
            || self.cursor.is_none()
            || self.catch_up
            || self.look
            || self.wishes.iter().any(is_open)
    }

    /// There is no watch for now, and nobody knows when there will be one. What it would have brought is read instead: the next
    /// question asks for what comes after the last known number. To be called now and then, and while the room
    /// [is behind](Self::is_behind).
    ///
    /// It does nothing while a watch is open or while something else has to be read first.
    pub fn catch_up(&mut self) {
        self.catch_up |= self.needs_watch();
    }

    /// Whether the computer has said that the room goes further than what is held.
    pub fn is_behind(&self) -> bool {
        !self.is_in_doubt && self.told.unwrap_or(0) > self.spans.newest().unwrap_or(0)
    }

    /// How far the room goes, by the last word of its computer or of the list. `None` while nobody has said it.
    pub fn head(&self) -> Option<u64> {
        self.told
    }

    /// The number from which a watch can go on when everything up to `cursor` is taken care of. A computer that lags behind
    /// the one before gets no number that it doesn't have yet.
    fn advanced(&self, cursor: u64) -> u64 {
        let known = self.spans.known_from(cursor);
        known.min(self.told.unwrap_or(0)).max(cursor)
    }

    /// The watch has ended, or couldn't be opened. [`watch`](Self::watch) then gives the next one.
    pub fn watch_ended(&mut self, ticket: Ticket) {
        if self.watch == Some(ticket) {
            self.watch = None;
        }
    }

    /// What has to be read now. `None` if nothing has to, or while something is being read: one question at a time.
    ///
    /// Each one goes back with [`answer`](Self::answer), [`too_large`](Self::too_large) or [`failed`](Self::failed).
    pub fn next_read(&mut self) -> Option<Ask> {
        if self.reading.is_some() {
            return None;
        }
        let (why, after, limit) = self.next_wish()?;
        let ask = self.ask("rooms.read_for_user", after, limit);
        self.reading = Some(Reading {
            ticket: ask.ticket,
            why,
            after,
            limit,
            told: self.told.unwrap_or(0),
            // Every answer names the members, so this one does, too.
            looks: std::mem::take(&mut self.look),
            mark: self.wants_mark,
        });
        Some(ask)
    }

    fn ask(&mut self, operation: &'static str, after: u64, limit: u64) -> Ask {
        self.asked += 1;
        let params = Params {
            room_id: self.room.as_str(),
            since_seq: after,
            limit,
        };
        Ask {
            ticket: Ticket {
                opening: self.opening,
                number: self.asked,
            },
            computer: self.computer.clone(),
            operation,
            // A text and two numbers can always be written.
            params: serde_json::to_string(&params).unwrap_or_default(),
        }
    }

    fn next_wish(&mut self) -> Option<(Why, u64, u64)> {
        if self.is_in_doubt {
            match self.comparable() {
                Some(seq) => return Some((Why::Compare(seq), seq - 1, 1)),
                None => self.begin_anew(self.told),
            }
        }
        let Some(cursor) = self.cursor else {
            return Some((Why::Head, 0, 1));
        };
        if self.catch_up {
            let after = self.spans.known_from(cursor);
            return Some((Why::Events, after, self.limit));
        }
        let told = self.told.unwrap_or(0);
        for wish in &self.wishes {
            let after = self.spans.known_from(wish.after);
            // A computer that lags behind doesn't have the rest yet. Its watch brings it.
            if after < wish.through && after < told {
                let limit = self.limit.min(wish.through - after);
                return Some((Why::Events, after, limit));
            }
        }
        let newest = self.spans.newest().unwrap_or(0);
        self.look.then_some((Why::Events, newest, 1))
    }

    /// The newest held event that this computer should have, too, and by whose id the logs can be compared.
    fn comparable(&self) -> Option<u64> {
        let highest = self.told.unwrap_or(u64::MAX);
        (self.events.range(..=highest).rev())
            .find(|(_, held)| held.event.id.is_some())
            .map(|(seq, _)| *seq)
    }

    /// Takes the answer to a reading. `false` if nobody waits for it any more, and then nothing has happened.
    ///
    /// # Errors
    ///
    /// [`Unexpected`] if it can't be read. The next question is then the same one, so the caller lets some time pass.
    pub fn answer(&mut self, ticket: Ticket, answer: &[u8]) -> Result<bool, Unexpected> {
        let Some(reading) = self.take_reading(ticket) else {
            return Ok(false);
        };
        let answer = match Answer::read(answer, reading.after) {
            Ok(answer) => answer,
            Err(unexpected) => {
                self.look |= reading.looks;
                return Err(unexpected);
            }
        };
        self.limit = (self.limit * 2).min(PAGE);
        self.about = answer.about;
        self.stands(answer.standing);
        if let Some(members) = answer.members {
            self.has_roster = true;
            if *self.roster.members != *members {
                self.roster = Roster::new(members);
            }
        }
        self.was_read = true;
        self.looked = self.looked.max(reading.mark);
        match reading.why {
            Why::Head => {
                if self.cursor.is_none() {
                    self.plan(answer.head);
                }
            }
            Why::Compare(seq) => self.compare(seq, answer.head, &answer.sent),
            Why::Events => {
                if answer.head < reading.told && self.beginnings < NEW_BEGINNINGS {
                    // The computer has less than it said itself. It may have begun its log anew.
                    self.watch = None;
                    self.cursor = None;
                    self.doubt();
                    if self.is_in_doubt {
                        self.told = Some(answer.head);
                    } else {
                        self.begin_anew(Some(answer.head));
                    }
                    return Ok(true);
                }
                self.told = self.told.max(Some(answer.head));
                // An answer with events goes as far as it says. One without says nothing useful, and then surely nothing
                // stands in the numbers that a page has.
                let through = match answer.sent.through() {
                    // Nothing is beyond the head, whatever a broken computer says.
                    Some(through) => through.min(answer.head.max(answer.sent.last())),
                    None => answer.head.min(reading.after + reading.limit),
                };
                let is_silent = answer.sent.events.is_empty();
                let sent = self.insert(reading.after, through, answer.sent.events);
                if sent.is_err() {
                    self.begin_anew(Some(answer.head));
                    return Ok(true);
                }
                if self.catch_up {
                    self.catch_up = false;
                    self.cursor = self.cursor.map(|cursor| self.advanced(cursor));
                }
                if is_silent {
                    self.read_the_end();
                }
            }
        }
        Ok(true)
    }

    fn take_reading(&mut self, ticket: Ticket) -> Option<Reading> {
        self.reading.take_if(|reading| reading.ticket == ticket)
    }

    fn stands(&mut self, standing: Standing) {
        self.can_post = standing.can_post.or(self.can_post);
        self.hub = standing.hub;
        if *self.pending != *standing.pending {
            self.pending = standing.pending;
        }
    }

    /// Whether the computer has the event `seq` with the same id as the held one.
    fn compare(&mut self, seq: u64, head: u64, sent: &Sent) {
        let id_here = self.events.get(&seq).and_then(|held| held.event.id.clone());
        let there = sent.events.iter().find(|event| event.seq == seq);
        let is_same = there.is_some_and(|event| event.id.is_some() && event.id == id_here);
        if is_same {
            // The same log, even if this computer hasn't all of it yet. So everything stays.
            self.is_in_doubt = false;
            self.told = Some(head.max(seq));
            self.plan(head.max(seq));
        } else if there.is_none() && head < seq {
            // It hasn't come that far. An older event tells.
            self.told = Some(head);
        } else {
            self.begin_anew(Some(head));
        }
    }

    /// The answer was refused as too large (`reply_too_large`). The next question asks for fewer events.
    pub fn too_large(&mut self, ticket: Ticket) {
        let Some(reading) = self.take_reading(ticket) else {
            return;
        };
        self.look |= reading.looks;
        if reading.limit > 1 {
            self.limit = reading.limit / 2;
            for wish in &mut self.wishes {
                // Older posts are read next to those that are there, or a gap would open between them.
                if wish.older_than.is_some() && self.spans.known_from(wish.after) == reading.after {
                    let page = self.limit.min(wish.through - reading.after);
                    wish.after = wish.through - page;
                }
            }
        } else if matches!(reading.why, Why::Compare(_)) {
            self.begin_anew(self.told);
        } else if reading.why == Why::Events && reading.after < reading.told {
            // Asking on and on wouldn't make it smaller. The person sees that something is there.
            let seq = reading.after + 1;
            let event = Event {
                seq,
                id: None,
                at: None,
                by: By::Unknown,
                label: None,
                machine: None,
                what: What::Unreadable { is_post: false },
            };
            let _ = self.insert(reading.after, seq, vec![event]);
        }
    }

    /// The question got no answer. [`next_read`](Self::next_read) gives it again; when to send it is the caller's to
    /// decide.
    pub fn failed(&mut self, ticket: Ticket) {
        if let Some(reading) = self.take_reading(ticket) {
            self.look |= reading.looks;
        }
    }

    /// Takes a notice of the watch. `false` if it comes from one that isn't the room's any more, and then nothing has
    /// happened.
    ///
    /// # Errors
    ///
    /// [`Unexpected`] if it can't be read. The room then reads what the notice should have brought, and
    /// [`watch`](Self::watch) gives a new watch after that.
    pub fn notice(&mut self, ticket: Ticket, notice: &[u8]) -> Result<bool, Unexpected> {
        let (Some(_), Some(cursor)) = (self.watch.filter(|open| *open == ticket), self.cursor)
        else {
            return Ok(false);
        };
        let notice = match Notice::read(notice, cursor) {
            Ok(notice) => notice,
            Err(unexpected) => {
                self.watch = None;
                self.catch_up = true;
                return Err(unexpected);
            }
        };
        match notice {
            Notice::Changes(sent, standing) => {
                self.stands(standing);
                match sent.through() {
                    Some(through) => {
                        let is_all = (sent.events.len() as u64) < PAGE;
                        self.look |= self.needs_members(&sent.events);
                        self.told = self.told.max(Some(through));
                        self.cursor = Some(through);
                        if self.insert(cursor, through, sent.events).is_err() {
                            self.begin_anew(Some(through));
                        } else if is_all {
                            self.read_the_end();
                        }
                    }
                    // It says that it goes further, and has no event. That is no word about what stands there.
                    None => self.missed(cursor, sent.served.unwrap_or(0)),
                }
            }
            Notice::Resync(seq) if seq > cursor => self.missed(cursor, seq),
            // Something is different, and no event has said what: the members, or the room itself.
            Notice::Resync(_) => self.look = true,
            Notice::Nothing => {}
        }
        Ok(true)
    }

    /// The watch has gone on to `through` without bringing what is there.
    fn missed(&mut self, cursor: u64, through: u64) {
        if through <= cursor {
            return;
        }
        self.told = self.told.max(Some(through));
        self.cursor = Some(through);
        let after = if through - cursor > TOO_FAR {
            through - PAGE
        } else {
            cursor
        };
        self.wish_first(after, through);
    }

    /// The computer has brought all that it has, and still it says that the room goes on. The last numbers may belong to
    /// events that nobody gets. A watch never mentions those, and only a reading can say so: without it, the room would
    /// wait for them for ever.
    fn read_the_end(&mut self) {
        let newest = self.spans.newest().unwrap_or(0);
        let told = self.told.unwrap_or(0);
        if told > newest && !self.wishes.iter().any(|wish| wish.through == told) {
            self.wish_first(newest, told);
        }
    }

    fn needs_members(&mut self, events: &[Event]) -> bool {
        let mut needs = false;
        for event in events {
            needs |= matches!(
                event.what,
                What::Came
                    | What::Invited { .. }
                    | What::Left
                    | What::Removed
                    // How the room stands says only a reading.
                    | What::Began
                    | What::Ended
                    | What::Cancelled
            );
            if let By::Member(author) = &event.by {
                needs |= event.label.is_none()
                    && !self.roster.has(author)
                    && self.looked_for.insert(author.clone());
            }
        }
        needs
    }

    /// The room goes up to `head`. Decides from where it's watched and what is read before.
    fn plan(&mut self, head: u64) {
        self.told = self.told.max(Some(head));
        let newest = self.spans.newest().unwrap_or(0);
        if self.spans.is_empty() || head.saturating_sub(newest) > TOO_FAR {
            self.cursor = Some(head);
            if head > 0 {
                self.wish_first(head.saturating_sub(PAGE), head);
            }
        } else {
            self.cursor = Some(newest.min(head));
            // The watch brings what is missing at the end, if there is anything. See `read_the_end`.
            self.look |= newest < head;
        }
        self.look |= !self.has_roster;
    }

    fn wish_first(&mut self, after: u64, through: u64) {
        let wish = Wish {
            after,
            through,
            older_than: None,
        };
        self.wishes.insert(0, wish);
    }

    /// What is held comes from a log that nobody serves any more.
    fn begin_anew(&mut self, head: Option<u64>) {
        self.beginnings = self.beginnings.saturating_add(1);
        self.events.clear();
        self.spans = Spans::default();
        self.ids.clear();
        self.sent.clear();
        self.agreed.clear();
        self.wishes.clear();
        self.looked_for.clear();
        self.watch = None;
        self.cursor = None;
        self.catch_up = false;
        self.is_in_doubt = false;
        self.was_read = false;
        self.unread = None;
        self.new_above = None;
        self.told = head;
        if let Some(head) = head {
            self.plan(head);
        }
    }

    /// Everything after `after` up to and with `through` is known now: these events, and no others.
    fn insert(&mut self, after: u64, through: u64, events: Vec<Event>) -> Result<(), AnotherLog> {
        let is_another = |event: &Event| {
            let held = self.events.get(&event.seq);
            let held = held.and_then(|held| held.event.id.as_ref());
            held.zip(event.id.as_ref())
                .is_some_and(|(held, it)| held != it)
        };
        if self.beginnings < NEW_BEGINNINGS && events.iter().any(is_another) {
            return Err(AnotherLog);
        }
        let newest_before = (self.events.values().rev())
            .find(|held| held.event.has_row())
            .map(|held| held.event.seq);
        let mut new = Vec::new();
        for mut event in events {
            let seq = event.seq;
            if seq > through || self.events.contains_key(&seq) {
                continue;
            }
            if let Some(id) = &event.id {
                // The same event under a second number is no second event.
                if *self.ids.entry(id.clone()).or_insert(seq) != seq {
                    event.what = What::LeftOut;
                }
            }
            if let What::Agreed {
                post: Some(post), ..
            } = &event.what
            {
                let agreed = self.agreed.entry(*post).or_default();
                agreed.insert(agreed.partition_point(|other| *other < seq), seq);
            }
            let command = (event.post())
                .filter(|_| event.by == By::Person)
                .and_then(|post| post.send_id.clone());
            let held = Held {
                is_known_by_command: command.is_some_and(|command| self.sent.insert(command)),
                begins: true,
                names_answered: true,
                event,
            };
            self.events.insert(seq, held);
            new.push(seq);
        }
        self.spans.add(after, through);
        for seq in &new {
            self.decide(*seq, &new, newest_before);
        }
        self.settle_wishes();
        self.find_first_unread();
        Ok(())
    }

    /// Decides what a new event's row has to say, from what stands above it at this moment.
    fn decide(&mut self, seq: u64, new: &[u64], newest_before: Option<u64>) {
        let event = &self.events[&seq].event;
        if !event.has_row() {
            return;
        }
        let above = |is_it: fn(&Event) -> bool| {
            (self.events.range(..seq).rev().map(|(_, held)| &held.event))
                .take_while(|above| self.spans.join(above.seq, seq))
                .find(|above| is_it(above))
        };
        let begins = above(Event::has_row).is_none_or(|above| {
            // The last row above a gap must not change either when the gap is filled.
            let closes_a_gap = newest_before.is_some_and(|newest| newest > seq);
            let was_there = new.binary_search(&above.seq).is_err();
            (closes_a_gap && was_there) || !self.goes_on(above, event)
        });
        let answered = event.post().and_then(|post| post.answers);
        let is_right_above =
            above(|above| above.post().is_some()).is_some_and(|above| Some(above.seq) == answered);
        if let Some(held) = self.events.get_mut(&seq) {
            held.begins = begins;
            held.names_answered = answered.is_some() && !is_right_above;
        }
    }

    /// Whether `event` stands together with the one directly above it.
    fn goes_on(&self, above: &Event, event: &Event) -> bool {
        match (&above.what, &event.what) {
            (What::Post(_), What::Post(_)) => {
                let between = above.at.zip(event.at);
                self.roster.same(&above.by, &event.by)
                    && between.is_some_and(|(one, other)| one.abs_diff(other) <= TOGETHER)
            }
            (What::Invited { .. }, What::Invited { .. }) => self.roster.same(&above.by, &event.by),
            (What::Came, What::Came)
            | (What::Left, What::Left)
            | (What::Removed, What::Removed) => true,
            _ => false,
        }
    }

    /// Takes away what has been read, and goes on where it was too little.
    fn settle_wishes(&mut self) {
        let mut wishes = std::mem::take(&mut self.wishes);
        wishes.retain_mut(|wish| {
            if self.spans.known_from(wish.after) < wish.through {
                return true;
            }
            let older = wish.older_than.and_then(|than| {
                let (first, _) = self.spans.around(than)?;
                let posts = self.events.range(first..than);
                let posts = posts
                    .filter(|(_, held)| held.event.post().is_some())
                    .count();
                (posts < FEW)
                    .then(|| self.page_before(first, than))
                    .flatten()
            });
            older.is_some_and(|older| {
                *wish = older;
                true
            })
        });
        self.wishes = wishes;
    }

    /// The page directly before the event `first`, for somebody who wants to see what is older than `than`.
    fn page_before(&self, first: u64, than: u64) -> Option<Wish> {
        let (below, above) = self.spans.gap_around(first.checked_sub(1)?)?;
        Some(Wish {
            after: above.saturating_sub(1 + self.limit).max(below),
            through: above - 1,
            older_than: Some(than),
        })
    }

    /// Looks for the first unread post by counting back from where the room ended when it was opened. The computer says only
    /// how many posts are unread, not which one is the first, so everything down to it has to be here.
    fn find_first_unread(&mut self) {
        let Some((head, unread)) = self.unread else {
            return;
        };
        let Some((first, _)) = self.spans.around(head) else {
            return;
        };
        let mut count = 0;
        for (seq, held) in self.events.range(first..=head).rev() {
            match held.event.what {
                What::Unreadable { is_post: false } => {
                    // Perhaps a post, perhaps not. A line in the wrong place would be worse than none.
                    self.unread = None;
                    return;
                }
                What::Post(_) | What::Unreadable { is_post: true }
                    if held.event.by != By::Person =>
                {
                    count += 1;
                }
                _ => {}
            }
            if count == unread {
                self.new_above = Some(*seq);
                self.unread = None;
                return;
            }
        }
        if first == 1 {
            self.unread = None;
        }
    }

    /// The person wants to see what the row [`RowKey::Gap`] with this number stands for: they have come close to it, or
    /// have tapped it. The page above the gap is read next.
    pub fn older(&mut self, gap: u64) {
        let Some((_, above)) = self.spans.gaps().find(|(below, _)| *below == gap) else {
            return;
        };
        // It's being read already, and with it whatever comes next.
        let is_wished = |wish: &Wish| wish.through == above - 1;
        if !self.wishes.iter().any(is_wished)
            && let Some(wish) = self.page_before(above, above)
        {
            self.wishes.push(wish);
        }
    }

    /// The person wants to see a post that another one names. If it isn't here, it's fetched with what stands around it.
    pub fn go_to(&mut self, seq: u64) -> Way {
        if seq == 0 {
            return Way::Gone;
        }
        if let Some(held) = self.events.get(&seq) {
            return match held.event.what {
                What::Post(_) | What::Unreadable { is_post: true } => Way::Here(held.key()),
                _ => Way::Gone,
            };
        }
        if seq > self.spans.newest().unwrap_or(0) {
            // The room's usual updates and reading will bring its new posts; the goal
            // doesn't make another request beyond the part the computer has announced.
            return Way::Coming;
        }
        let Some((below, above)) = self.spans.gap_around(seq) else {
            return Way::Gone;
        };
        let is_wished = |wish: &Wish| wish.after < seq && seq <= wish.through;
        if !self.wishes.iter().any(is_wished) {
            let wish = if above - seq <= PAGE {
                Wish {
                    after: above.saturating_sub(1 + PAGE).max(below),
                    through: above - 1,
                    older_than: Some(above),
                }
            } else {
                let after = seq.saturating_sub(1 + BEFORE_A_GOAL).max(below);
                Wish {
                    after,
                    through: (after + PAGE).min(above - 1),
                    older_than: None,
                }
            };
            self.wishes.insert(0, wish);
        }
        Way::Coming
    }

    /// How far the person has read when the newest row on the screen has the number `seq` ([`Row::seq`](crate::Row::seq)).
    /// [`Reads::seen`](crate::Reads::seen) makes the call of it.
    ///
    /// Events without a row directly behind it are read with it, or a room that ends with one would stay unread for ever.
    /// It never goes up to another row. `None` if the room has nothing there.
    pub fn read_to(&self, seq: u64) -> Option<ReadTo> {
        let seq = seq.min(self.spans.newest()?);
        let (_, last) = self.spans.around(seq)?;
        let behind = self.events.range(seq + 1..=last.max(seq + 1));
        let next = behind
            .map(|(_, held)| held)
            .find(|held| held.event.has_row());
        let through = next.map_or(last, |next| next.event.seq - 1);
        Some(ReadTo {
            room: self.room.clone(),
            computer: self.computer.clone(),
            through,
            head: self.told,
            left: self.unread_behind(through),
        })
    }

    fn unread_behind(&self, seq: u64) -> Option<(u64, u64)> {
        let told = self.told?;
        if self.spans.known_from(seq) < told {
            return None;
        }
        let (mut unread, mut names_person) = (0, 0);
        for (_, held) in self.events.range(seq + 1..) {
            match &held.event.what {
                What::Unreadable { is_post: false } => return None,
                What::Unreadable { is_post: true } => unread += 1,
                What::Post(post) if held.event.by != By::Person => {
                    unread += 1;
                    names_person += u64::from(post.names_person);
                }
                _ => {}
            }
        }
        Some((unread, names_person))
    }

    /// The `eventId` of each post of the person that is held. A post that the phone has sent, and whose id is here, has
    /// arrived.
    pub fn arrived(&self) -> impl Iterator<Item = &str> {
        (self.events.values())
            .filter(|held| held.event.by == By::Person && held.event.post().is_some())
            .filter_map(|held| held.event.id.as_deref())
    }

    /// The send ids of committed posts, which are known even if the sending computer never answered.
    pub fn sent_posts(&self) -> impl Iterator<Item = &str> {
        self.events.values().filter_map(|held| {
            let post = held.event.post()?;
            post.send_id.as_deref()
        })
    }

    /// The moment from which on nothing is missing up to the newest event. `None` if nobody can say it.
    pub fn whole_since(&self) -> Option<Millis> {
        let (first, last) = self.spans.last()?;
        let mut events = self.events.range(first..=last);
        events.find_map(|(_, held)| held.event.at)
    }

    /// What has to be kept on the disk, so that the room stands there at once the next time. `None` if there is nothing to
    /// keep. It has at most the 50 newest events and 128,000 bytes.
    pub fn to_file(&self) -> Option<Vec<u8>> {
        // Events that may come from a log that is gone must not replace those of the last time.
        (!self.is_in_doubt).then(|| kept::write(self)).flatten()
    }

    pub(crate) fn knows_all_members(&self) -> bool {
        self.has_roster && !self.look
    }
}
