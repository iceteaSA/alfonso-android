//! Where the pages, the keeper and the driver meet.
//!
//! None of the three knows another one. Everything that one of them says and another one has to hear goes through here,
//! by this table:
//!
//! | From | To | Rule | In |
//! |---|---|---|---|
//! | driver: a notice | pages, then keeper | `UnreadableNotice` when the pages couldn't read it, else `Notice` | [`report`](Meeting::report) |
//! | driver: the keys of a computer for alerts | the work loop, then keeper | `Refused` when they can't be read, else `Answered`. The number of the pairing is that of the moment at which they were asked for | [`sender_keys_answered`](Meeting::sender_keys_answered) |
//! | driver: an answer | pages, then keeper | `Failed` when the pages couldn't read it, `AnsweredInPart` when they name another page, else `Answered` | [`answered`](Meeting::answered) |
//! | driver: a reading was refused, has failed or was too slow | pages, then keeper | for the pages it's all the same: no answer will come | [`report`](Meeting::report) |
//! | driver: the end of a session | pages, then keeper | the pages hear for each reading in it that no answer will come | [`forget_session`](Meeting::forget_session) |
//! | keeper `OpenWatch` | driver | with the cursor of the pages, or without one | [`open_watch`](Meeting::open_watch) |
//! | keeper `Read` | pages, then driver | the pages say what the call has to name. Nothing to ask: back to the keeper | [`read`](Meeting::read) |
//! | keeper `ReadNextPage` | driver | the page that the pages have named | [`do_it`](Meeting::do_it) |
//! | keeper `ForgetReading` | driver, pages | | [`do_it`](Meeting::do_it) |
//! | keeper `Stands` | pages `Reach` | with the moment at which the computer was last there, which is noted here | [`stands`](Meeting::stands) |
//! | keeper `Account`, `CheckAccount` | driver | the pages hear nothing of it, because it says nothing about a computer | [`do_it`](Meeting::do_it) |
//! | keeper `Offline`, `Save` | pages | | [`do_it`](Meeting::do_it) |
//! | pages `read_anew` | keeper `MustRead` | only what wasn't in the list before | [`listen`](Meeting::listen) |
//! | pages `store`, `changed` | the work loop | | [`listen`](Meeting::listen) |
//! | sessions, updates, the paired computers, cards that came by themselves | [`Doing`](crate::doing::Doing) | as [`Fact`]s, through the work loop | [`take_facts`](Meeting::take_facts) |
//! | the rows of an open page | [`Doing`](crate::doing::Doing) | what it asks for, when something may have changed | [`see`](Meeting::see) |
//!
//! The board of the page that is shown has a table of its own, in `boards`, and so have the history of a Fonso, in `details`,
//! the room that is shown, in `rooms`, the Fonsos' pictures, in `faces`, the notes on documents, in `notes`, and what may be
//! done without asking, in `permissions`.
//!
//! What the keeper hears can lead to actions that make the pages say something that the keeper has to hear. So its events
//! wait in a queue, and [`tell`](Meeting::tell) goes on until there is none.

mod boards;
mod capture;
mod chats;
mod details;
mod documents;
mod endings;
mod faces;
mod features;
mod notes;
mod permissions;
mod reasons;
mod rooms;
mod wording;

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use phone_approval::phone_signed::OwnFonso;
use phone_changes::{Answer, ClearDnd, SetDnd, Tap, Whom};
use phone_join::Proof;
use phone_link::{
    Action, ComputerId, Event, Keeper, LinkId, Rank, ReadingId, Refusal, Standing, Thing, Wanted,
    WatchEnd, WatchId,
};
use phone_pictures::{Event as PictureEvent, Found};
use phone_rooms::Ticket;
use phone_views::{
    Asked, Batch, BoardAsked, ChatOf, ComputerKey, DockCommand, FonsoId, HistoryAsked, Input, Json,
    Millis, NeedsKey, Now, Output, Part, Reach, RoomHears, RoomId, Runs, Saved, ShareTargets,
    StoreAction, UnreadKind, ViewId, Views, Whereabouts,
};

use crate::alerts::{AlertsNote, From, KeysSaid, ListNow};
use crate::app::PairedRow;
use crate::calls::{self, Call};
use crate::core::Record;
use crate::doing::{
    Fact, Seen, SeenApprovals, SeenChat, SeenComputer, SeenNames, SeenQuestion, SharePlace, Sleep,
    Wants, vault_of,
};
use crate::driver::{Driver, LookNumber, Order, Report, SessionId};
use crate::kotlin::{Membership, Note, View};
use crate::sharing::ShareTo;
use boards::Boards;
use capture::Capture;
pub(crate) use capture::{PairingPage, StatusSource};
use faces::Faces;
pub(crate) use faces::ToDo;
use permissions::{Allowed, Lists};
use phone_notes::RunsOn;
#[doc(hidden)]
pub use wording::permissions_in_words;

/// After this time in front the phone knows of each session whether it lives: they were checked at the return, and one that
/// has died meanwhile was found.
const AWAKE: Millis = 60_000;

/// A loop in front that hasn't run for so long was stopped. See [`Meeting::runs`].
const SLEPT: Millis = 30_000;

/// After it has left the front, the app closes everything within half a minute. When that comes more than a second late,
/// Android had stopped the app.
const AWAKE_IN_THE_BACK: Millis = 31_000;

/// Where the app is, and since when.
#[derive(Clone, Copy)]
enum Place {
    Front(Millis),
    Back {
        since: Millis,
        /// It was [surely awake](Meeting::is_surely_awake) until then.
        was_awake: bool,
    },
}

/// A paired computer.
struct Computer {
    key: ComputerKey,
    /// Its number for the keeper. A computer that is paired anew gets a new one.
    id: ComputerId,
    link: Option<LinkId>,
    /// The session in the link, as far as the phone knows.
    session: Option<SessionId>,
    /// The computer said that it no longer knows this phone. Only a new session can say otherwise.
    refuses_phone: bool,
    /// A service of it has said something in this session.
    has_spoken: bool,
    /// The time of day until which the phone surely knew what is so there: a service of it said something, or a session
    /// lived in which one had. See [`was_there`](Meeting::was_there).
    last_seen: Option<Millis>,
    /// The number of its pairing in the store. It's a higher one when it's paired once more.
    pairing: Option<i64>,
    capture: Capture,
    /// What its own machine is called, by its pairing or by the first hello after it. Another one can have the same.
    machine: Option<String>,
    /// What its vault is called. It follows from the key, and is worked out once.
    vault: Option<Arc<str>>,
    /// What the latest own-proof answer said about access to this pairing's vault.
    vault_held: bool,
    /// When the list of each part that is there now was asked for.
    asked: HashMap<Part, Millis>,
    /// The session in which it has said where the Fonsos are, as long as no later question for it has failed.
    places_from: Option<SessionId>,
    fleet_from: Option<SessionId>,
    /// When it has last said something about its questions.
    questions_came: Millis,
    /// The last moment at which each list was surely right. See [`is_right_until`](Meeting::is_right_until).
    right_at: HashMap<Part, Millis>,
    /// When the last notice about its approvals came, or their list was asked for.
    approvals_from: Millis,
    /// When the link was made, and when each check of it was ordered that has no answer yet, by the time of day.
    linked_at: Option<Millis>,
    checks: VecDeque<Millis>,
    /// The storage may have an older moment. The pages have it write those of answers and notices, and know of nothing else.
    is_unsaved: bool,
    /// What is waited for of its permissions.
    lists: Lists,
}

/// An open watch.
struct Watch {
    computer: ComputerKey,
    thing: Thing,
    link: LinkId,
    /// The time of day at which it was opened.
    opened_at: Millis,
    /// The room that it's of, and what the pages know this watch by.
    room: Option<(RoomId, Ticket)>,
    /// The same moment on the clock that only runs forward.
    opened: Millis,
}

/// A reading that is under way.
struct Reading {
    computer: ComputerKey,
    thing: Thing,
    link: LinkId,
    session: SessionId,
    /// The time of day at which its last page was asked for.
    asked_at: Millis,
    /// What the pages want back with the answer. `None` for a thing that they know nothing of.
    asked: Option<(Part, Asked)>,
    /// The same for the board of a Fonso, which is no part of a computer.
    board: Option<BoardAsked>,
    /// The same for a page that asks by itself what it wants to know.
    page: Option<OfAPage>,
    /// When its first page was asked for.
    begun: Millis,
    /// The page that the last answer has named.
    next: Option<Json>,
    /// The same for what asks by itself.
    then: Option<Call>,
    /// The number of the computer's pairing when it was asked.
    pairing: Option<i64>,
}

/// Names the question that was asked for a page, for the page itself.
#[derive(Clone)]
enum OfAPage {
    History(HistoryAsked),
    Room(RoomId, Ticket),
}

/// What the person has touched.
pub(crate) enum TappedRow {
    /// A Fonso on the home page.
    Fonso(FonsoId),
    /// A row of the bell.
    Need(NeedsKey),
}

/// The parts that need the open keys.
struct Linked {
    keeper: Keeper,
    driver: Box<dyn Driver>,
    file_name: String,
}

type Needed = (ComputerKey, Part);

pub(crate) struct Meeting {
    views: Views,
    linked: Option<Linked>,
    record: Record,
    signed_in: bool,
    /// The driver, too, has said that the phone belongs to an account. Before that it may still have to finish something that was
    /// interrupted, and must not be ordered to connect.
    has_joined: bool,
    computers: Vec<Computer>,
    last_id: u32,
    /// The page that is shown.
    view: View,
    is_desk: bool,
    /// Whose board is beside an open chat, even if a sheet is on top.
    board_beside_chat: Option<FonsoId>,
    boards: Boards,
    histories: details::Histories,
    rooms: rooms::Rooms,
    allowed: Allowed,
    faces: Faces,
    place: Place,
    /// Since when the loop runs without a long gap, and when it last ran. See [`runs`](Self::runs).
    awake_since: Millis,
    ran: Now,
    watches: HashMap<WatchId, Watch>,
    readings: HashMap<ReadingId, Reading>,
    /// What the pages wanted to be read after their last input, without what was begun since.
    needed: HashSet<Needed>,
    /// What of it the keeper hasn't heard yet.
    untold: Vec<Needed>,
    /// What the keeper has to hear next.
    events: VecDeque<Event>,
    news: Vec<ViewId>,
    store: Vec<StoreAction>,
    /// Where everything was when a computer was dropped. Set only when `store` says to forget one.
    whereabouts: Option<Whereabouts>,
    views_wake_at: Option<Millis>,
    /// What the other half of the loop has to hear.
    facts: Vec<Fact>,
    /// The lists or what stands around them may be others than at the last look.
    may_differ: bool,
    /// The same for the open chat, which also has to know of the sessions.
    chats_may_differ: bool,
    /// The same for the documents.
    documents_may_differ: bool,
    /// The same for the links in a room, whose files are where their authors are.
    links_may_differ: bool,
    /// The same for the Fonsos, as the features know them.
    fonsos_may_differ: bool,
    /// The same for [`paired_rows`](Self::paired_rows).
    paired_may_differ: bool,
    /// A computer was paired or removed, or its session changed. A delayed answer or a new message changes none of those.
    paired_sessions_may_differ: bool,
    /// The same for [`share_targets`](Self::share_targets).
    share_may_differ: bool,
    /// What computers have said about the phone's proof, until somebody takes it.
    own_proofs: Vec<OwnProofSaid>,
    /// The keys for alerts that computers have named, until somebody takes them.
    sender_keys: Vec<KeysSaid>,
    apart: Apart,
}

/// The sessions that not everybody may use, by the numbers of their computers. See
/// [`sessions_are_apart`](Meeting::sessions_are_apart).
#[derive(Default, PartialEq)]
struct Apart {
    only_for_what_waits: Vec<u32>,
    held: Vec<u32>,
}

/// What a computer has said about the phone's proof, as it came.
pub(crate) struct OwnProofSaid {
    pub computer: ComputerKey,
    pub session: SessionId,
    pub body: Vec<u8>,
}

impl Meeting {
    /// The pages with what the storage has kept. Nothing is connected yet.
    pub fn new(
        saved: Saved,
        restored: Vec<Input>,
        pictures: Found,
        membership: &Membership,
        view: View,
        record: Record,
        time: crate::clock::Time,
    ) -> Self {
        let now = time.now();
        let mut meeting = Self {
            views: Views::new(saved),
            linked: None,
            record,
            signed_in: false,
            has_joined: false,
            computers: Vec::new(),
            last_id: 0,
            view,
            is_desk: false,
            board_beside_chat: None,
            boards: Boards::new(),
            histories: details::Histories::default(),
            rooms: rooms::Rooms::default(),
            allowed: Allowed::new(),
            faces: Faces::new(pictures, time),
            // Until there is a driver, there's no session whose life could count.
            place: Place::Front(now.steady),
            awake_since: now.steady,
            ran: now,
            watches: HashMap::new(),
            readings: HashMap::new(),
            needed: HashSet::new(),
            untold: Vec::new(),
            events: VecDeque::new(),
            news: Vec::new(),
            store: Vec::new(),
            whereabouts: None,
            views_wake_at: None,
            facts: Vec::new(),
            may_differ: true,
            chats_may_differ: true,
            documents_may_differ: true,
            links_may_differ: true,
            fonsos_may_differ: true,
            paired_may_differ: true,
            paired_sessions_may_differ: true,
            share_may_differ: true,
            own_proofs: Vec::new(),
            sender_keys: Vec::new(),
            apart: Apart::default(),
        };
        meeting.pair(membership, now);
        let mut strangers = HashSet::new();
        for input in restored {
            let (computer, last_answer) = match &input {
                Input::Restored {
                    computer,
                    last_answer,
                    ..
                } => (computer, Some(*last_answer)),
                // It has a moment of its own, which says nothing about anything else.
                Input::RestoredBoard(kept) => (&kept.computer, None),
                Input::RestoredRoom(kept) => (&kept.computer, None),
                _ => continue,
            };
            match meeting
                .computers
                .iter_mut()
                .find(|its| its.key == *computer)
            {
                Some(its) => its.last_seen = its.last_seen.max(last_answer),
                // It was unpaired, and the app ended before its last answers were deleted.
                None => {
                    strangers.insert(computer.clone());
                    continue;
                }
            }
            meeting.show(input, now);
        }
        if !strangers.is_empty() {
            meeting.whereabouts = Some(meeting.views.whereabouts());
            let forget = strangers.into_iter().map(StoreAction::Forget);
            meeting.store.extend(forget);
        }
        meeting.show_board(now);
        meeting.show_the_others(now);
        meeting
    }

    /// From here on, computers are connected, watched and read.
    pub fn link(
        &mut self,
        driver: Box<dyn Driver>,
        file_name: String,
        seed: u64,
        network: bool,
        front: bool,
        now: Now,
    ) {
        self.linked = Some(Linked {
            keeper: Keeper::new(seed),
            driver,
            file_name,
        });
        self.place = match self.place {
            // The keys can have taken long. All that time the app was in front, so what comes now is from now.
            Place::Front(since) if front => Place::Front(since),
            Place::Back { .. } if front => Place::Front(now.steady),
            _ => Place::Back {
                since: now.steady,
                was_awake: false,
            },
        };
        self.tell_membership();
        if !network {
            self.events.push_back(Event::NetworkGone);
        }
        if front {
            self.events.push_back(Event::Front);
        }
        self.settle(now);
    }

    pub fn is_linked(&self) -> bool {
        self.linked.is_some()
    }

    // What the person and the phone do

    /// The phone belongs to an account or doesn't, and these are the paired computers now.
    pub fn pair(&mut self, membership: &Membership, now: Now) {
        let stays = |its: &Computer| membership.computers.iter().any(|one| one.key == its.key);
        let goes = !self.computers.iter().all(stays);
        self.paired_sessions_may_differ |=
            goes || self.computers.len() != membership.computers.len();
        // Words that the person has written for a Fonso or a question stay if that is on another computer. That's asked
        // before the computer is dropped: without its answers, an outdated answer of another computer could count.
        let mut before = goes.then(|| self.views.whereabouts());
        // The pages first: a computer that they don't know couldn't be shown as connecting.
        self.show(Input::Computers(membership.computers.clone()), now);
        if let Some(before) = &mut before {
            // Several computers can have the same room, and another one serves it from now on.
            before.rooms = self.views.whereabouts().rooms;
        }
        self.whereabouts = before.or(self.whereabouts.take());
        let mut old = std::mem::take(&mut self.computers);
        // Without a number for each computer, none of them can be believed.
        let has_numbers = membership.pairings.len() == membership.computers.len();
        for (place, paired) in membership.computers.iter().enumerate() {
            if self.find(&paired.key).is_some() {
                continue;
            }
            let known = old.iter().position(|computer| computer.key == paired.key);
            let computer = known.map(|index| old.swap_remove(index));
            let mut computer = computer.unwrap_or_else(|| {
                self.last_id += 1;
                Computer {
                    key: paired.key.clone(),
                    id: ComputerId(self.last_id),
                    link: None,
                    session: None,
                    refuses_phone: false,
                    has_spoken: false,
                    last_seen: None,
                    pairing: None,
                    capture: Capture::default(),
                    machine: None,
                    vault: vault_of(&paired.key).map(Into::into),
                    vault_held: false,
                    asked: HashMap::new(),
                    places_from: None,
                    fleet_from: None,
                    questions_came: Millis::MIN,
                    right_at: HashMap::new(),
                    approvals_from: 0,
                    linked_at: None,
                    checks: VecDeque::new(),
                    is_unsaved: false,
                    lists: Lists::default(),
                }
            });
            let pairing = has_numbers.then(|| membership.pairings[place]);
            if computer.pairing != pairing {
                // A link keeps the pairing it dialled with, even across sessions. A new
                // pairing for the same peer needs a new link before it supplies evidence.
                if computer.link.is_some() && pairing.is_some() {
                    self.events.push_back(Event::ConnectAnew(computer.id));
                }
                computer.capture = Capture::default();
                computer.vault_held = false;
                computer.pairing = pairing;
            }
            let machine = paired.box_id.as_ref().map(ToString::to_string);
            // It can come with the first hello, long after the pairing. The features and the open cards know by it which computer is meant.
            let is_new = computer.machine != machine;
            self.fonsos_may_differ |= is_new;
            self.may_differ |= is_new;
            computer.machine = machine;
            self.computers.push(computer);
        }
        for gone in old {
            self.faces.hears(PictureEvent::Silent(gone.key));
        }
        self.signed_in = membership.signed_in;
        self.facts.push(Fact::Paired(self.paired()));
        self.permissions_know_the_paired(now);
        self.tell_membership();
        self.settle(now);
    }

    /// Whether the driver says that the phone belongs to an account.
    pub fn has_joined(&mut self, has_joined: bool, now: Now) {
        if self.has_joined != has_joined {
            self.has_joined = has_joined;
            self.tell_membership();
            self.settle(now);
        }
    }

    /// The link to this computer is made anew.
    pub fn connect_anew(&mut self, computer: &ComputerKey, now: Now) {
        if let Some(id) = self.find(computer).map(|its| its.id) {
            self.tell(Event::ConnectAnew(id), now);
        }
    }

    /// The session with this computer, as far as the phone knows.
    pub fn session_with(&self, computer: &ComputerKey) -> Option<SessionId> {
        self.find(computer)?.session
    }

    /// The same by the number of the computer.
    pub fn session_of(&self, number: u32) -> Option<SessionId> {
        self.computers
            .iter()
            .find(|its| its.id.0 == number)?
            .session
    }

    /// What computers have said about the phone's proof since the last call.
    pub fn take_own_proofs(&mut self) -> Vec<OwnProofSaid> {
        std::mem::take(&mut self.own_proofs)
    }

    // For the alerts

    /// Whether an alert could be shown. Without that, no computer is asked for its keys.
    pub fn alerts(&mut self, may_come: bool, now: Now) {
        self.tell(Event::Alerts(may_come), now);
    }

    /// The keys for alerts that computers have named since the last call.
    pub fn take_sender_keys(&mut self) -> Vec<KeysSaid> {
        std::mem::take(&mut self.sender_keys)
    }

    /// Whether this computer still has the same session and the same pairing.
    pub fn is_still(&self, from: &From) -> bool {
        let mut computers = self.computers.iter();
        computers.any(|its| {
            its.id.0 == from.number
                && its.session == Some(from.session)
                && its.pairing == Some(from.pairing)
        })
    }

    pub fn key_of(&self, number: u32) -> Option<ComputerKey> {
        let its = self.computers.iter().find(|its| its.id.0 == number);
        its.map(|its| its.key.clone())
    }

    /// The computer has other keys by now than those that the phone has named.
    pub fn reads_sender_keys_again(&mut self, number: u32, now: Now) {
        let event = Event::MustRead(ComputerId(number), Thing::SenderKeys);
        self.tell(event, now);
    }

    /// Read the proof again on the current session, not on the one that used to offer these operations.
    pub fn reads_own_proof_again(&mut self, session: SessionId, now: Now) {
        if let Some(its) = self
            .computers
            .iter()
            .find(|its| its.session == Some(session))
        {
            self.tell(Event::MustRead(its.id, Thing::OwnProof), now);
        }
    }

    /// This list has to be read once more, although nothing says that it has changed.
    pub fn reads_again(&mut self, number: u32, part: Part, now: Now) {
        self.tell(Event::MustRead(ComputerId(number), thing_of(part)), now);
    }

    /// The last moment at which this list was surely right. `None` when it isn't there as a whole.
    pub fn right_at(&self, number: u32, part: Part) -> Option<Millis> {
        let computer = self.computers.iter().find(|its| its.id.0 == number)?;
        let right_at = computer.right_at.get(&part).copied()?;
        self.views
            .is_whole_list(&computer.key, part)
            .then_some(right_at)
    }

    /// While this is so, no list of questions can say that one is over: it may have moved with its Fonso, or a computer that is
    /// there has still to say where the Fonsos are.
    pub fn questions_may_be_missing(&self) -> bool {
        let mut computers = self.computers.iter();
        self.views.questions_may_be_missing()
            || computers.any(|its| its.session.is_some() && self.views.places_are_wanted(&its.key))
    }

    /// When this computer has last said something about its questions, on the clock that only runs forward.
    pub fn questions_came(&self, number: u32) -> Millis {
        let its = self.computers.iter().find(|its| its.id.0 == number);
        its.map_or(Millis::MIN, |its| its.questions_came)
    }

    /// The same list with everything that waits in it.
    pub fn whole_list(&self, number: u32, part: Part) -> Option<ListNow> {
        let right_at = self.right_at(number, part)?;
        let computer = self.key_of(number)?;
        Some(ListNow {
            waiting: self.views.whole_list(&computer, part)?,
            computer,
            right_at,
        })
    }

    fn questions_come(&mut self, key: &ComputerKey, part: Part, now: Now) {
        if part == Part::Questions
            && let Some(its) = self.computers.iter_mut().find(|its| its.key == *key)
        {
            its.questions_came = now.steady;
        }
    }

    /// A notice has just brought this list up to date, over a watch that was opened at `opened`.
    ///
    /// While the app is surely awake, the notice is from just now. That can be wrong by half a minute, because nobody notices when
    /// Android stops the app for a shorter time, and the notice has travelled, too. So half a minute is taken off. Otherwise the
    /// notice can have waited here for an hour, and proves no more than that the list was right after the watch had been opened.
    fn is_right_until(&mut self, key: &ComputerKey, part: Part, opened: Millis, now: Now) {
        if !self.views.is_whole_list(key, part) {
            return;
        }
        let at = if self.is_surely_awake(now) {
            opened.max(now.steady.saturating_sub(SLEPT))
        } else {
            opened
        };
        if let Some(its) = self.computers.iter_mut().find(|its| its.key == *key) {
            let right_at = its.right_at.entry(part).or_insert(at);
            *right_at = at.max(*right_at);
        }
    }

    /// Where everything would be if this computer were gone.
    pub fn whereabouts_without(&self, computer: &ComputerKey) -> Whereabouts {
        self.views.whereabouts_without(computer)
    }

    /// What the Fonsos on this computer are called, in the order of the home page. One without a name isn't among them.
    pub(crate) fn fonso_names_on(&self, computer: &ComputerKey) -> Vec<String> {
        let on_it = (self.views.known_fonsos()).filter(|its| its.on.as_ref() == Some(computer));
        on_it
            .filter_map(|its| Some(its.name?.to_string()))
            .collect()
    }

    /// The paired computers with their numbers.
    pub fn paired(&self) -> Vec<(u32, ComputerKey)> {
        let computers = self.computers.iter();
        computers.map(|its| (its.id.0, its.key.clone())).collect()
    }

    pub fn paired_sessions_changed(&mut self) -> bool {
        std::mem::take(&mut self.paired_sessions_may_differ)
    }

    pub fn paired_sessions(&self) -> impl Iterator<Item = (&ComputerKey, Option<SessionId>)> {
        self.computers.iter().map(|its| (&its.key, its.session))
    }

    pub(crate) fn approval_key_sessions(
        &self,
    ) -> impl Iterator<Item = (&ComputerKey, Option<(SessionId, i64)>)> {
        self.computers
            .iter()
            .map(|its| (&its.key, its.session.zip(its.pairing)))
    }

    pub fn refuses_phone(&self, computer: &ComputerKey) -> bool {
        self.find(computer).is_some_and(|its| its.refuses_phone)
    }

    /// Tells the keeper of the account and the computers, and what the page needs of them.
    fn tell_membership(&mut self) {
        let signed_in = self.signed_in && self.has_joined;
        self.events.push_back(Event::SignedIn(signed_in));
        let ids = self.computers.iter().map(|computer| computer.id).collect();
        self.events.push_back(Event::Paired(ids));
        self.want();
    }

    /// The person looks at this page now. If it's that of a Fonso, that one is chosen with it: it stands above the dock.
    pub fn look_at(&mut self, view: View, beside: Option<FonsoId>, now: Now) {
        if view != View::Permissions {
            self.leave_the_permissions();
        }
        if let View::Fonso(fonso) = &view {
            if self.views.chosen() != Some(fonso) {
                self.show(Input::Dock(DockCommand::Chosen(fonso.clone())), now);
            }
        } else {
            self.choose_whom_it_stands_at(now);
        }
        let was_passed = self.stops_passing();
        if self.view != view || self.board_beside_chat != beside || was_passed {
            self.view = view;
            self.board_beside_chat = beside;
            if !self.is_desk || was_passed || self.shown_board_has_changed() {
                self.show_board(now);
            }
            self.show_the_others(now);
        }
        self.want();
        self.settle(now);
    }

    pub fn changes_layout(&mut self, is_desk: bool, beside: Option<FonsoId>, now: Now) {
        self.choose_whom_it_stands_at(now);
        self.stops_passing();
        self.is_desk = is_desk;
        self.board_beside_chat = beside;
        self.show_board(now);
        self.faces.look_elsewhere();
        self.want();
        self.settle(now);
    }

    pub fn chosen(&self) -> Option<&FonsoId> {
        self.views.chosen()
    }

    pub fn board_beside_chat(&self) -> Option<&FonsoId> {
        self.board_beside_chat.as_ref()
    }

    /// The same for the pages beside that of a Fonso.
    fn show_the_others(&mut self, now: Now) {
        self.show(Input::ShownFilter(self.view == View::Filter), now);
        self.show_details(now);
        self.show_room(now);
        self.faces.look_elsewhere();
    }

    pub fn front(&mut self, away: Millis, now: Now) {
        self.place = Place::Front(now.steady);
        self.show(Input::Front { away }, now);
        self.faces.hears(PictureEvent::Front);
        self.rooms.say_it_again();
        self.tell(Event::Front, now);
        self.begin_the_permissions(now);
    }

    /// The app has left the front. These computers stay connected, because something is under way there.
    pub fn back(&mut self, keep: &[u32], now: Now) {
        self.faces.hears(PictureEvent::Back);
        for index in 0..self.computers.len() {
            self.was_there(index, now);
        }
        self.boards_stand(now);
        // Android may end the app before it has rested there.
        self.choose_whom_it_stands_at(now);
        if let Place::Front(_) = self.place {
            let was_awake = self.is_surely_awake(now);
            self.place = Place::Back {
                since: now.steady,
                was_awake,
            };
        }
        if self.allowed.are_looked_at() {
            // Nobody looks at them now, and they are all that is read by the clock.
            self.want();
        }
        if self.is_linked() {
            // It answers with `Save`.
            self.keep(keep, &[], now);
        } else {
            self.show(Input::Leaving, now);
        }
        // After the pages, which name the moment of the last answer. That a quiet session has lived since is newer.
        for computer in &mut self.computers {
            if std::mem::take(&mut computer.is_unsaved)
                && let Some(at) = computer.last_seen
            {
                let computer = computer.key.clone();
                self.store.push(StoreAction::LastAnswer { computer, at });
            }
        }
    }

    /// The app is in the back, and only these computers have to be connected. Those to `find` have to say where the Fonsos are.
    pub fn keep(&mut self, keep: &[u32], find: &[u32], now: Now) {
        let ids = |numbers: &[u32]| numbers.iter().map(|its| ComputerId(*its)).collect();
        let (keep, find) = (ids(keep), ids(find));
        self.tell(Event::Back { keep, find }, now);
    }

    /// These sessions are there only for what waits, and those that are `held` not even for that yet. Nobody else hears of them.
    pub fn sessions_are_apart(&mut self, only_for_what_waits: Vec<u32>, held: Vec<u32>) {
        let apart = Apart {
            only_for_what_waits,
            held,
        };
        if self.apart != apart {
            self.apart = apart;
            self.chats_may_differ = true;
            self.documents_may_differ = true;
            self.links_may_differ = true;
        }
    }

    pub fn network(&mut self, is_there: bool, now: Now) {
        // Before there was a keeper, the pages have heard from here that the network is gone. The keeper waits a moment before
        // it says so, and never takes back what it hasn't said.
        if is_there || !self.is_linked() {
            self.show(Input::Offline(!is_there), now);
        }
        if self.is_linked() {
            let event = if is_there {
                Event::NetworkChanged
            } else {
                Event::NetworkGone
            };
            self.tell(event, now);
        }
    }

    /// Something of the person that only the pages have to know.
    pub fn show(&mut self, input: Input, now: Now) {
        let output = self.views.handle(input, now);
        self.listen(output);
    }

    /// The same, when the keeper has to hear at once what follows from it.
    pub fn input(&mut self, input: Input, now: Now) {
        self.show(input, now);
        self.settle(now);
    }

    // What the driver tells

    pub fn check_computer(&mut self, computer: &phone_views::ComputerKey) {
        if let Some(link) = self
            .computers
            .iter()
            .find(|its| &its.key == computer)
            .and_then(|its| its.link)
        {
            self.order(Order::Check(link));
        }
    }

    pub fn phone_slept(&mut self, now: Now) {
        self.tell(Event::PhoneSlept, now);
    }

    pub fn report(&mut self, report: Report, now: Now) {
        match report {
            Report::SessionUp(link, session) => {
                self.forget_session(link, now);
                let mut computers = self.computers.iter_mut();
                if let Some(computer) = computers.find(|its| its.link == Some(link)) {
                    computer.session = Some(session);
                    computer.capture = Capture::default();
                    self.may_differ |= computer.refuses_phone;
                    computer.refuses_phone = false;
                    self.paired_sessions_may_differ = true;
                    self.chats_may_differ = true;
                    self.documents_may_differ = true;
                    self.links_may_differ = true;
                    computer.checks.clear();
                    computer.has_spoken = false;
                    let key = computer.key.clone();
                    self.faces.hears(PictureEvent::Answers(key));
                    self.facts.push(Fact::SessionUp(computer.id.0));
                }
                self.tell(Event::SessionUp(link), now);
            }
            Report::SessionDown(link) => {
                self.forget_session(link, now);
                self.tell(Event::SessionDown(link), now);
            }
            Report::PairingIdentity(session, identity) => {
                self.knows_pairing_identity(session, identity)
            }
            Report::Carries(link, carries) => {
                let mut computers = self.computers.iter();
                if let Some(computer) = computers.find(|its| its.link == Some(link)) {
                    self.facts.push(Fact::Carries(computer.id.0, carries));
                }
            }
            // It says nothing about when the computer was last there. The end of the session does, by its own rule: the
            // phone may have been asleep since this was sent.
            Report::Restarting(link) => self.tell(Event::Restarting(link), now),
            Report::LinkAlive(link) => {
                let mut computers = self.computers.iter_mut();
                if let Some(computer) = computers.find(|its| its.link == Some(link)) {
                    // Several checks can be under way, and nobody says which one this answers. The first is the safe one:
                    // the moment can be too old then, and never too new.
                    let asked_at = computer.checks.pop_front();
                    // When only the link answers, what the pages show gets older all the same.
                    if computer.session.is_some() && computer.has_spoken {
                        let key = computer.key.clone();
                        self.heard(&key, asked_at, now);
                    }
                }
                self.tell(Event::LinkAlive(link), now);
            }
            Report::LinkRefused(link) => {
                let computer = self.computers.iter().find(|its| its.link == Some(link));
                if let Some((key, linked_at)) = computer.map(|its| (its.key.clone(), its.linked_at))
                {
                    self.heard(&key, linked_at, now);
                }
                self.tell(Event::LinkRefused(link), now);
            }
            Report::LinkAway(link, reason) => {
                if matches!(
                    reason,
                    Some(phone_link::Away::RemovedByComputer | phone_link::Away::NotPaired)
                ) && let Some(computer) =
                    self.computers.iter_mut().find(|its| its.link == Some(link))
                    && !computer.refuses_phone
                {
                    computer.refuses_phone = true;
                    self.may_differ = true;
                    self.chats_may_differ = true;
                    self.facts.push(Fact::RefusesPhone(computer.id.0));
                }
                self.tell(Event::LinkAway(link, reason), now);
            }
            Report::NoCommonVersion(link, older) => {
                let older = match older {
                    phone_views::Older::ThisApp => phone_link::Older::ThisApp,
                    phone_views::Older::TheOther => phone_link::Older::TheOther,
                };
                self.tell(Event::NoCommonVersion(link, older), now);
            }
            Report::OperationsChanged(link) => {
                self.offers_others(link);
                let its = self.computers.iter().find(|its| its.link == Some(link));
                self.facts
                    .extend(its.map(|its| Fact::OffersOthers(its.id.0)));
                self.tell(Event::OperationsChanged(link), now);
            }
            Report::Notice(id, body) => self.noticed(id, body, now),
            Report::WatchEnded(id, end) => self.watch_ended(id, end, now),
            Report::Answered(id, bodies) => self.answered(id, bodies, now),
            Report::Refused(id, refusal, code, why) => {
                if let Some(reading) = self.readings.remove(&id) {
                    if reading.thing == Thing::Permissions {
                        self.heard(&reading.computer, Some(reading.asked_at), now);
                        let refused = (id, refusal);
                        let said = (code.as_str(), why.as_ref());
                        return self.permissions_refused(refused, &reading.computer, said, now);
                    }
                    if reading.thing == Thing::SenderKeys {
                        let refused = AlertsNote::KeysNotNamed(reading.computer.clone(), refusal);
                        (self.record)(Note::Alerts(refused));
                    }
                    self.heard(&reading.computer, Some(reading.asked_at), now);
                    match reading.page.clone() {
                        Some(OfAPage::History(asked)) => {
                            return self.history_refused(id, reading, asked, refusal, now);
                        }
                        Some(OfAPage::Room(room, ticket)) => {
                            return self.room_refused(id, reading, (room, ticket), refusal, now);
                        }
                        None => {}
                    }
                    self.give_up(&reading, now);
                    self.board_failed(&reading, Some(refusal), now);
                    self.tell(Event::Refused(id, refusal), now);
                }
            }
            Report::Failed(id) => {
                if let Some(reading) = self.readings.remove(&id) {
                    self.page_brought_nothing(&reading, true, now);
                    self.permissions_were_waited_for(id, &reading.computer, now);
                    self.give_up(&reading, now);
                    self.board_failed(&reading, None, now);
                    self.tell(Event::Failed(id), now);
                }
            }
            Report::TooSlow(id) => {
                if let Some(reading) = self.readings.remove(&id) {
                    self.page_brought_nothing(&reading, true, now);
                    self.permissions_were_waited_for(id, &reading.computer, now);
                    self.give_up(&reading, now);
                    self.board_failed(&reading, None, now);
                    self.tell(Event::TooSlow(id), now);
                }
            }
            Report::Membership(membership) => self.pair(&membership, now),
            // The other half of the loop has made them.
            Report::ChangeLeaves(_)
            | Report::ChangeHandedOver(..)
            | Report::ChangeEnded(..)
            | Report::Looked(..)
            | Report::LookNotSent(_) => {}
            // The requests of the account belong to no computer, see `devices`.
            Report::Devices(_)
            | Report::Deleting(_)
            | Report::Removing(_)
            | Report::ContentReported(..)
            | Report::SignatureWanted { .. } => {}
            // These are for the part that signs in, pairs and signs out.
            Report::ProofWanted { .. }
            | Report::NewProofKeyWanted { .. }
            | Report::AccountEnded(_)
            | Report::AccountTrouble(_)
            | Report::ProofKeysAreOver
            | Report::Departed(_)
            | Report::DepartureRoundEnded
            | Report::Routed(_)
            | Report::Standing(_)
            | Report::Joining(_)
            | Report::PairingWith(..)
            | Report::AccountComputers(_)
            | Report::OwnName(_)
            | Report::Adding(_)
            | Report::LeavePrepared(..)
            | Report::LeavingToSign(..)
            | Report::Chat(_)
            | Report::Feature(_)
            | Report::Offers(..)
            | Report::ServiceWords(..)
            | Report::Secrets(..)
            | Report::Web(..)
            | Report::Posted(..)
            | Report::Left(..) => {}
        }
    }

    fn noticed(&mut self, id: WatchId, body: Vec<u8>, now: Now) {
        // One of a watch that was closed crosses the order to close it.
        let Some(watch) = self.watches.get(&id) else {
            return;
        };
        let (computer, thing) = (watch.computer.clone(), watch.thing);
        let (opened_at, opened) = (watch.opened_at, watch.opened);
        let watch_room = watch.room.clone();
        self.heard(&computer, Some(opened_at), now);
        if let Some(fonso) = self.boards.fonso(thing).cloned() {
            return self.board_noticed(id, (computer, fonso), opened_at, body, now);
        }
        if let Some(its) = watch_room {
            return self.room_noticed(id, &computer, its, body, now);
        }
        let Some(part) = part_of(thing) else {
            return self.tell(Event::Notice(id), now);
        };
        self.questions_come(&computer, part, now);
        if part == Part::Approvals {
            // What becomes of a card after its end is said only here, and the lists don't keep it.
            if let Some(card) = calls::card_in(&body) {
                self.facts.push(Fact::Came(computer.clone(), card));
            }
            if let Some(its) = self.computers.iter_mut().find(|its| its.key == computer) {
                its.approvals_from = now.steady;
                (self.facts).extend(time_in(its.id, &body, None));
            }
        }
        let key = computer.clone();
        let notice = Input::Notice {
            computer,
            part,
            body,
        };
        let output = self.views.handle(notice, now);
        let is_garbled = !output.unreadable.is_empty();
        self.listen(output);
        let event = if is_garbled {
            Event::UnreadableNotice(id)
        } else {
            self.is_right_until(&key, part, opened, now);
            if part == Part::Fleet
                && self.views.fleet_watch_has_list(&key)
                && let Some(its) = self.computers.iter_mut().find(|its| its.key == key)
            {
                its.fleet_from = its.session;
            }
            Event::Notice(id)
        };
        self.tell(event, now);
    }

    fn watch_ended(&mut self, id: WatchId, end: WatchEnd, now: Now) {
        let Some(watch) = self.watches.remove(&id) else {
            return;
        };
        match end {
            // For the keeper everything else in the session is over with this word, too.
            WatchEnd::SessionGone => self.forget_session(watch.link, now),
            WatchEnd::NotSent => {}
            _ => self.heard(&watch.computer, Some(watch.opened_at), now),
        }
        self.board_watch_is_over(&watch, Some(end), now);
        self.room_watch_is_over(&watch, now);
        (self.record)(Note::WatchEnded(watch.computer, watch.thing, end));
        self.tell(Event::WatchEnded(id, end), now);
    }

    fn answered(&mut self, id: ReadingId, bodies: Vec<Vec<u8>>, now: Now) {
        let Some(reading) = self.readings.get(&id) else {
            return;
        };
        let computer = reading.computer.clone();
        let (asked, begun, asked_at) = (reading.asked, reading.begun, reading.asked_at);
        let session = reading.session;
        self.heard(&computer, Some(asked_at), now);
        let Some((part, asked)) = asked else {
            return match self.readings.remove(&id) {
                Some(reading) if reading.thing == Thing::OwnProof => {
                    if let Some(its) = self.computers.iter_mut().find(|its| its.key == computer) {
                        for proof in bodies
                            .iter()
                            .filter_map(|body| phone_wire::read_own_proof(body).ok())
                        {
                            let accepted = proof.state == phone_wire::ProofState::Accepted;
                            if its.session == Some(reading.session)
                                && its.pairing == reading.pairing
                            {
                                its.capture.proven = accepted && proof.session_proven == Some(true);
                                its.vault_held = proof.vault_held;
                            }
                            // Older computers can lack the session field; signing keeps its existing behavior then.
                            let proven = accepted && proof.session_proven != Some(false);
                            self.facts.push(Fact::Proved(its.id.0, proven));
                        }
                    }
                    if let Some(its) = self
                        .find(&computer)
                        .filter(|its| its.session == Some(reading.session))
                        && let Some(proof) = bodies
                            .iter()
                            .filter_map(|body| phone_wire::read_own_proof(body).ok())
                            .next_back()
                    {
                        self.facts.push(Fact::AppProof(its.id.0, app_proof(&proof)));
                    }
                    self.own_proofs
                        .extend(bodies.into_iter().map(|body| OwnProofSaid {
                            computer: computer.clone(),
                            session: reading.session,
                            body,
                        }));
                    self.tell(Event::Answered(id), now);
                }
                Some(reading) if reading.thing == Thing::SenderKeys => {
                    self.sender_keys_answered(id, reading, &bodies, now);
                }
                Some(reading) if reading.thing == Thing::Permissions => {
                    self.permissions_answered(id, &computer, &bodies, now);
                }
                Some(reading) => match reading.page.clone() {
                    Some(OfAPage::History(asked)) => {
                        self.history_answered(id, &reading, asked, bodies, now);
                    }
                    Some(OfAPage::Room(room, ticket)) => {
                        self.room_answered(id, reading, (room, ticket), bodies, now);
                    }
                    None => self.board_answered(id, reading, bodies, now),
                },
                None => self.tell(Event::Answered(id), now),
            };
        };
        if part == Part::Places {
            // It may say that a Fonso has moved, and then nobody watches over its old board any more.
            self.boards_stand(now);
        }
        self.questions_come(&computer, part, now);
        if part == Part::Approvals
            && let Some(its) = self.computers.iter().find(|its| its.key == computer)
        {
            let times = bodies
                .iter()
                .filter_map(|body| time_in(its.id, body, Some(begun)));
            self.facts.extend(times);
        }
        let key = computer.clone();
        let answer = Input::Answer {
            computer,
            part,
            asked,
            bodies,
        };
        let mut output = self.views.handle(answer, now);
        let is_unreadable = (output.unreadable.iter()).any(|it| it.kind == UnreadKind::Answer);
        let next = output.next_page.pop().map(|(_, _, _, page)| page);
        if let Some(computer) = output.new_names.take() {
            self.faces.hears(PictureEvent::NamesChanged(computer));
        }
        self.listen(output);
        let event = match next {
            Some(page) => {
                if let Some(reading) = self.readings.get_mut(&id) {
                    reading.next = Some(page);
                }
                Event::AnsweredInPart(id)
            }
            None => {
                self.readings.remove(&id);
                if is_unreadable {
                    self.places_are_doubtful(&key, part);
                    Event::Failed(id)
                } else {
                    if let Some(its) = self.computers.iter_mut().find(|its| its.key == key) {
                        its.asked.insert(part, begun);
                        let right_at = its.right_at.entry(part).or_insert(begun);
                        *right_at = begun.max(*right_at);
                        if part == Part::Approvals {
                            its.approvals_from = its.approvals_from.max(begun);
                        }
                        if part == Part::Places {
                            its.places_from = Some(session);
                        }
                        if part == Part::Fleet {
                            its.fleet_from = Some(session);
                        }
                    }
                    Event::Answered(id)
                }
            }
        };
        self.tell(event, now);
    }

    /// A computer has named the keys with which it signs its alerts.
    ///
    /// An answer that can't be read counts as a refusal and not as a failure. After a failure it would be asked again and again, and
    /// would always say the same.
    fn sender_keys_answered(
        &mut self,
        id: ReadingId,
        reading: Reading,
        bodies: &[Vec<u8>],
        now: Now,
    ) {
        let body = bodies.first().map_or(&[][..], Vec::as_slice);
        let its = self
            .computers
            .iter()
            .find(|its| its.key == reading.computer);
        let from = its.zip(reading.pairing).map(|(its, pairing)| {
            let from = From {
                computer: reading.computer.clone(),
                number: its.id.0,
                session: reading.session,
                pairing,
            };
            (from, its.machine.clone())
        });
        match phone_wire::read_sender_keys(body) {
            Ok(said) => {
                self.sender_keys
                    .extend(from.map(|(from, machine)| KeysSaid {
                        from,
                        machine,
                        keys: said.keys,
                        takes_seal_key: said.takes_seal_key,
                        takes_secret_ids: said.takes_secret_ids,
                    }));
                self.tell(Event::Answered(id), now);
            }
            Err(why) => {
                let why = why.reason().to_owned();
                (self.record)(Note::Alerts(AlertsNote::KeysUnreadable(
                    reading.computer,
                    why,
                )));
                self.tell(Event::Refused(id, Refusal::NotNow), now);
            }
        }
    }

    /// Notes that a service of this computer has said something, for the time when it doesn't answer any more.
    ///
    /// The word may have waited here while Android had stopped the app, for an hour. So unless the app is surely awake, it
    /// proves no more than that the computer was there after it had been asked, at `asked_at`: when the reading was begun,
    /// the watch opened or the check ordered.
    fn heard(&mut self, key: &ComputerKey, asked_at: Option<Millis>, now: Now) {
        let is_awake = self.is_surely_awake(now);
        if let Some(computer) = self.computers.iter_mut().find(|its| its.key == *key) {
            computer.has_spoken = true;
            let at = if is_awake { Some(now.real) } else { asked_at };
            // A moment in the future was written down when the phone's clock was wrong.
            let known = computer.last_seen.filter(|seen| *seen <= now.real);
            computer.last_seen = known.max(at.map(|at| at.min(now.real)));
            computer.is_unsaved = true;
        }
    }

    /// A session of this computer lives, or has just ended. If it was surely alive until now, the computer was there until
    /// now, although it may have said nothing for hours. When it has said nothing at all in this session, the pages still
    /// show what they knew from an earlier one, and the moment stays that of the earlier one.
    ///
    /// That's certain only while the app is [surely awake](Self::is_surely_awake). After an hour in a pocket, the phone finds
    /// out at the return that a session is gone, and nobody knows since when.
    fn was_there(&mut self, index: usize, now: Now) {
        let is_certain = self.is_surely_awake(now);
        let computer = &mut self.computers[index];
        if is_certain && computer.session.is_some() && computer.has_spoken {
            computer.last_seen = Some(now.real);
            computer.is_unsaved = true;
        }
    }

    /// Whether the app has been awake for long enough to know of each session whether it lives, so that what it hears now
    /// is from now.
    ///
    /// So it must have been in front for a while, without a gap in which Android had stopped it. A moment after it has left
    /// the front it's still awake. What is told later may be from an app that was stopped meanwhile.
    ///
    /// It can be wrong by half a minute: nobody notices when the app is stopped for a shorter time than that.
    fn is_surely_awake(&self, now: Now) -> bool {
        let span = |since: Millis| now.steady.saturating_sub(since);
        match self.place {
            Place::Front(since) => span(since) >= AWAKE && span(self.awake_since) >= AWAKE,
            Place::Back { since, was_awake } => was_awake && span(since) <= AWAKE_IN_THE_BACK,
        }
    }

    /// The work loop runs. To be said before anything else in each turn.
    ///
    /// Android can stop an app before it has heard that it left the front. Afterwards it looks as if it had been in front
    /// all the time, and what waits then may be from an hour ago. But a loop in front never sleeps for long: whoever waits
    /// for the app's next batch asks it every 20 seconds. So after a longer gap nobody can say what went on, and it takes a
    /// while until the app counts as awake again. What was so when the loop ran last is noted, because nobody else knows it.
    pub fn runs(&mut self, now: Now) {
        let last = std::mem::replace(&mut self.ran, now);
        if now.steady.saturating_sub(last.steady) >= SLEPT {
            for index in 0..self.computers.len() {
                self.was_there(index, last);
            }
            self.boards_stand(last);
            self.awake_since = now.steady;
        }
    }

    /// Everything in the session of this link is over. The keeper doesn't name the readings one by one.
    ///
    /// The pages have to hear of each. The keeper owes itself what a reading should have brought, but it can
    /// forget something with all its debts. Then only the pages know that it's missing. While they still waited for this answer, they would never ask for it again.
    fn forget_session(&mut self, link: LinkId, now: Now) {
        if let Some(index) = (self.computers.iter()).position(|its| its.link == Some(link)) {
            self.was_there(index, now);
            let computer = self.computers[index].key.clone();
            self.board_session_is_over(&computer, now);
            let its = &mut self.computers[index];
            its.checks.clear();
            if its.session.take().is_some() {
                self.paired_sessions_may_differ = true;
                self.fonsos_may_differ = true;
                self.chats_may_differ = true;
                self.documents_may_differ = true;
                self.links_may_differ = true;
                self.facts.push(Fact::SessionDown(its.id.0));
                self.faces.hears(PictureEvent::Silent(computer));
            }
        }
        let over = self.watches.extract_if(|_, watch| watch.link == link);
        for watch in over.map(|(_, watch)| watch).collect::<Vec<_>>() {
            self.room_watch_is_over(&watch, now);
        }
        let over = self.readings.extract_if(|_, reading| reading.link == link);
        for (id, reading) in over.collect::<Vec<_>>() {
            self.page_brought_nothing(&reading, false, now);
            self.permissions_brought_nothing(id, &reading.computer);
            self.give_up(&reading, now);
        }
        self.wait_for_the_silent(now);
    }

    /// A page that asks by itself hears that this has brought nothing.
    fn page_brought_nothing(&mut self, reading: &Reading, is_tried_again: bool, now: Now) {
        match reading.page.clone() {
            Some(OfAPage::History(asked)) => {
                self.history_brought_nothing(&reading.computer, asked, is_tried_again, now);
            }
            Some(OfAPage::Room(room, ticket)) => {
                let hears = if is_tried_again {
                    RoomHears::Failed
                } else {
                    RoomHears::GaveUp
                };
                self.room_hears(&reading.computer, (room, ticket), hears, now);
            }
            None => {}
        }
    }

    /// Tells the pages that no answer will come. See [`forget_session`](Self::forget_session) for why they must know.
    ///
    /// Not for the fleet. The keeper gives a reading of it up when its watch has begun to bring everything. The pages would
    /// ask for the fleet again because of the lost answer, and that means to close the watch and to open it anew.
    fn give_up(&mut self, reading: &Reading, now: Now) {
        if let Some((part, asked)) = reading.asked
            && part != Part::Fleet
        {
            self.places_are_doubtful(&reading.computer, part);
            let failed = Input::Failed {
                computer: reading.computer.clone(),
                part,
                asked,
            };
            self.show(failed, now);
        }
    }

    /// The computer was asked for the places of its Fonsos because they may be others, and nothing has come. So what it has said before
    /// isn't certain any more.
    fn places_are_doubtful(&mut self, computer: &ComputerKey, part: Part) {
        let mut computers = self.computers.iter_mut();
        if part == Part::Places
            && let Some(its) = computers.find(|its| its.key == *computer)
        {
            its.places_from = None;
            self.fonsos_may_differ = true;
        }
    }

    // What the pages say

    /// Takes what the pages have answered.
    fn listen(&mut self, output: Output) {
        self.may_differ = true;
        self.chats_may_differ = true;
        self.documents_may_differ = true;
        self.links_may_differ = true;
        self.fonsos_may_differ = true;
        self.paired_may_differ = true;
        self.allowed.names_may_differ();
        self.share_may_differ = true;
        for unread in output.unreadable {
            (self.record)(Note::Unreadable {
                computer: unread.computer,
                part: unread.part,
                kind: unread.kind,
                reason: unread.reason,
            });
        }
        self.news = output.changed;
        let shows = output.room_shows.into_iter().map(Fact::RoomShows);
        self.facts.extend(shows);
        let read = output.read.into_iter();
        let read = read.map(|(computer, read)| Fact::Read(computer, read));
        self.facts.extend(read);
        for mut action in output.store {
            // The pages take what they hear for news. When it was from is known only here.
            if let StoreAction::LastAnswer { computer, at } = &mut action
                && let Some(seen) = self.find(computer).and_then(|its| its.last_seen)
            {
                *at = seen.min(*at);
            }
            self.store.push(action);
        }
        self.views_wake_at = output.wake_at;
        // The list names a part again and again until it's there. Hearing it twice would make the keeper close the watch
        // of the fleet that it has just opened for the first time.
        let needed: HashSet<Needed> = output.read_anew.into_iter().collect();
        self.untold.retain(|part| needed.contains(part));
        // A set gives its things in another order each time, and the computers would be asked in that order. Sorted, the same run is
        // always the same, and a test that fails once fails again.
        let mut new: Vec<Needed> = needed.difference(&self.needed).cloned().collect();
        new.sort();
        self.untold.extend(new);
        self.needed = needed;
    }

    /// What the pages want of this part is under way.
    fn is_under_way(&mut self, computer: &ComputerKey, part: Part) {
        let is_it = |needed: &Needed| needed.1 == part && needed.0 == *computer;
        self.untold.retain(|needed| !is_it(needed));
    }

    // What the keeper hears and does

    fn tell(&mut self, event: Event, now: Now) {
        self.events.push_back(event);
        self.settle(now);
    }

    /// Goes on until nobody has anything more to say.
    fn settle(&mut self, now: Now) {
        loop {
            while let Some(event) = self.events.pop_front() {
                let Some(linked) = &mut self.linked else {
                    // It hears of everything that holds then, once there is one.
                    continue;
                };
                for action in linked.keeper.handle(event, now.steady) {
                    self.do_it(action, now);
                }
            }
            // Only now, because what the keeper has just heard may already have led to the reading that is wanted.
            for (key, part) in std::mem::take(&mut self.untold) {
                if let Some(computer) = self.find(&key) {
                    let event = Event::MustRead(computer.id, thing_of(part));
                    self.events.push_back(event);
                }
            }
            let follows = |this: &mut Self| {
                // All of them, because each looks at a page of its own.
                let of_the_fonso = this.follow_the_fonso();
                let of_the_room = this.follow_the_room();
                this.follow_the_history(now) || of_the_fonso || of_the_room
            };
            if self.events.is_empty() && !follows(self) {
                break;
            }
        }
    }

    fn do_it(&mut self, action: Action, now: Now) {
        match action {
            Action::Account(open) => self.order(Order::Account(open)),
            Action::CheckAccount => self.order(Order::CheckAccount),
            Action::Connect(id, link) => {
                if let Some(computer) = self.computers.iter_mut().find(|its| its.id == id) {
                    computer.link = Some(link);
                    computer.linked_at = Some(now.real);
                    let computer = computer.key.clone();
                    self.order(Order::Connect { link, computer });
                }
            }
            Action::Disconnect(link) => {
                self.order(Order::Disconnect(link));
                self.forget_session(link, now);
                let mut computers = self.computers.iter_mut();
                if let Some(computer) = computers.find(|its| its.link == Some(link)) {
                    computer.link = None;
                }
            }
            Action::Check(link) => {
                let mut computers = self.computers.iter_mut();
                if let Some(computer) = computers.find(|its| its.link == Some(link)) {
                    computer.checks.push_back(now.real);
                }
                self.order(Order::Check(link));
            }
            Action::OpenWatch {
                watch,
                computer,
                thing,
                from_nothing,
            } => self.open_watch(watch, computer, thing, from_nothing, now),
            Action::CloseWatch(watch) => {
                if let Some(watch) = self.watches.remove(&watch) {
                    self.board_watch_is_over(&watch, None, now);
                    self.room_watch_is_over(&watch, now);
                }
                self.order(Order::CloseWatch(watch));
            }
            Action::Read {
                reading,
                computer,
                thing,
                patience,
            } => match (thing, self.boards.fonso(thing).cloned()) {
                (Thing::Details(number), _) => {
                    self.read_history(reading, (computer, thing), number, patience, now);
                }
                (Thing::Room(number), _) => {
                    self.read_room(reading, (computer, thing), number, patience, now);
                }
                (Thing::Permissions, _) => self.read_permissions(reading, computer, patience, now),
                (_, Some(fonso)) => {
                    self.read_board(reading, (computer, thing), &fonso, patience, now);
                }
                _ => self.read(reading, computer, thing, patience, now),
            },
            Action::ReadNextPage {
                reading: id,
                patience,
            } => {
                let reading = self.readings.get_mut(&id);
                let call = reading.and_then(|its| {
                    its.asked_at = now.real;
                    let next = its.next.take();
                    let next = next.and_then(|page| calls::page(its.thing, &page));
                    Some((its.session, its.then.take().or(next)?))
                });
                match call {
                    Some((session, call)) => self.order(Order::Read {
                        reading: id,
                        session,
                        calls: vec![call],
                        patience,
                    }),
                    // Nobody has named another page, so none can come.
                    None => self.events.push_back(Event::Failed(id)),
                }
            }
            Action::ForgetReading(id) => {
                self.order(Order::ForgetReading(id));
                if let Some(reading) = self.readings.remove(&id) {
                    self.page_brought_nothing(&reading, false, now);
                    self.permissions_brought_nothing(id, &reading.computer);
                    self.give_up(&reading, now);
                }
            }
            Action::Stands(id, standing) => self.stands(id, standing, now),
            Action::Offline(offline) => self.show(Input::Offline(offline), now),
            Action::WereFound { computer, is_known } => {
                self.facts.push(Fact::WereFound(computer.0, is_known));
            }
            Action::Save => self.show(Input::Leaving, now),
        }
    }

    fn open_watch(
        &mut self,
        watch: WatchId,
        id: ComputerId,
        thing: Thing,
        from_nothing: bool,
        now: Now,
    ) {
        let Some((key, link, session)) = self.linked_computer(id) else {
            return;
        };
        if let Thing::Room(number) = thing {
            return self.watch_room(watch, (id, thing), number, now);
        }
        let part = part_of(thing);
        // The pages are asked in any case, because they give up here what the last watch has brought only in part. They
        // know best whether a watch can go on from what they hold: after a reading of the fleet it can't.
        let cursor = part.and_then(|part| self.views.cursor(&key, part));
        let cursor = cursor.filter(|_| !from_nothing);
        let call = match self.boards.fonso(thing) {
            Some(fonso) => calls::watch_board(thing, fonso),
            None => calls::watch(thing, cursor.as_ref()),
        };
        let Some(call) = call else {
            return;
        };
        if let Some(part) = part {
            if part != Part::Fleet {
                // The cursor doesn't say that the list is complete, and the keeper may have forgotten that it isn't.
                if self.needed.contains(&(key.clone(), part)) {
                    self.untold.push((key.clone(), part));
                }
            } else if cursor.is_none() {
                // This watch brings all rows, which is what the pages want.
                self.is_under_way(&key, part);
            }
        }
        let open = Watch {
            computer: key,
            thing,
            link,
            opened_at: now.real,
            room: None,
            opened: now.steady,
        };
        self.watches.insert(watch, open);
        self.order(Order::OpenWatch {
            watch,
            session,
            call,
        });
    }

    fn read(
        &mut self,
        reading: ReadingId,
        id: ComputerId,
        thing: Thing,
        patience: Millis,
        now: Now,
    ) {
        let Some((key, link, session)) = self.linked_computer(id) else {
            return;
        };
        let part = part_of(thing);
        let begun = part.and_then(|part| Some((part, self.views.begin(&key, part)?)));
        let mut calls = Vec::new();
        let mut asked = None;
        match begun {
            Some((part, begun)) => {
                self.is_under_way(&key, part);
                self.needed.remove(&(key.clone(), part));
                calls = calls::read(thing, begun.if_revision.as_deref(), &begun.fonsos);
                asked = Some((part, begun.asked));
            }
            None if part.is_none() => calls = calls::read(thing, None, &[]),
            None => {}
        }
        if calls.is_empty() {
            // Places before the first names. The pages ask for them by themselves when there are names, so for them this
            // reading stays under way: if it failed, they would ask at once, again and again.
            return self.events.push_back(Event::NothingToRead(reading));
        }
        let open = Reading {
            computer: key,
            thing,
            link,
            session,
            asked_at: now.real,
            asked,
            board: None,
            page: None,
            begun: now.steady,
            next: None,
            then: None,
            pairing: self
                .computers
                .iter()
                .find(|its| its.id == id)
                .and_then(|its| its.pairing),
        };
        self.readings.insert(reading, open);
        self.order(Order::Read {
            reading,
            session,
            calls,
            patience,
        });
    }

    fn stands(&mut self, id: ComputerId, standing: Standing, now: Now) {
        let Some(computer) = self.computers.iter().find(|its| its.id == id) else {
            return;
        };
        let last_answer = computer.last_seen;
        let reach = match standing {
            Standing::Connecting => Reach::Connecting { last_answer },
            Standing::Answering => Reach::Answering,
            Standing::Silent => Reach::silent(last_answer),
            Standing::LinkFailed => Reach::Silent {
                last_answer,
                reason: phone_views::SilentReason::Failed,
            },
            Standing::MayBeUnpaired => Reach::Silent {
                last_answer,
                reason: phone_views::SilentReason::MayBeUnpaired,
            },
            Standing::AccountUnreachable => Reach::Silent {
                last_answer,
                reason: phone_views::SilentReason::AccountUnreachable,
            },
            Standing::Updating => Reach::Updating,
            Standing::Refused => Reach::Refused { last_answer },
            Standing::NotPaired => Reach::NotPaired { last_answer },
            Standing::TooOld(older) => Reach::TooOld {
                older: match older {
                    phone_link::Older::ThisApp => phone_views::Older::ThisApp,
                    phone_link::Older::TheOther => phone_views::Older::TheOther,
                },
                last_answer,
            },
        };
        let is_updating = standing == Standing::Updating;
        self.facts.push(Fact::Updating(id.0, is_updating));
        let computer = computer.key.clone();
        self.show(Input::Reach { computer, reach }, now);
    }

    /// Every order for the driver goes through here.
    fn order(&mut self, order: Order) {
        debug_assert!(
            order.calls_as_listed(),
            "a call of the wrong kind: {order:?}"
        );
        if let Some(linked) = &mut self.linked {
            linked.driver.take(order);
        }
    }

    // The other half of the loop

    /// Gives the driver an order of the other half. `false` if there's no driver yet.
    pub fn hand_on(&mut self, order: Order) -> bool {
        self.order(order);
        self.is_linked()
    }

    /// Whether this half has ordered this look.
    pub fn has_ordered(&self, look: LookNumber) -> bool {
        self.looks_for_a_picture(look) || self.looks_into_a_history(look)
    }

    /// The answer to a look that this half has ordered.
    pub fn looked(&mut self, look: LookNumber, answer: Option<Answer>, now: Now) {
        if self.looks_into_a_history(look) {
            self.history_looked(look, answer, now);
        } else {
            self.picture_looked(look, answer);
        }
    }

    /// What the other half has to hear, in the order in which it has happened.
    pub fn take_rooms_read(&mut self) -> Vec<(RoomId, u64)> {
        self.views.take_rooms_read()
    }

    pub fn take_facts(&mut self) -> Vec<Fact> {
        self.permissions_want_something();
        std::mem::take(&mut self.facts)
    }

    /// Whether [`see`](Self::see) can bring something new since the last time that somebody asked.
    pub fn may_differ(&mut self) -> bool {
        std::mem::take(&mut self.may_differ)
    }

    pub(crate) fn offers_changed(&mut self) {
        self.may_differ = true;
    }

    /// The paired computers for their page, if they may be other ones or stand otherwise than at the last call.
    pub fn paired_rows(&mut self) -> Option<Vec<PairedRow>> {
        if !std::mem::take(&mut self.paired_may_differ) {
            return None;
        }
        let counts = self.views.fonsos_on_each();
        let rows = self.views.computers().into_iter().zip(counts);
        let rows = rows.map(|((key, name, reach), fonsos)| PairedRow {
            alerts: !self.views.is_quiet(&key),
            key,
            name,
            reach,
            fonsos,
            proof: Proof::NotKnownYet,
        });
        Some(rows.collect())
    }

    // Sharing from another app

    /// Whether [`share_targets`](Self::share_targets) can bring something new since the last time that somebody asked.
    pub fn share_may_differ(&mut self) -> bool {
        std::mem::take(&mut self.share_may_differ)
    }

    /// To whom something can be shared, and whether that's worth anything yet.
    pub fn share_targets(&self, fonsos: &[FonsoId], rooms: &[RoomId]) -> (ShareTargets, bool) {
        let targets = self.views.share_targets(fonsos, rooms);
        (targets, self.views.share_targets_are_known())
    }

    /// Where a target is now. `None` when no paired computer has it any more.
    pub fn share_place(&self, to: &ShareTo) -> Option<SharePlace> {
        match to {
            ShareTo::Fonso(fonso) => {
                (!self.views.is_gone(fonso)).then(|| SharePlace::Fonso(self.chat_of(fonso)))
            }
            ShareTo::Room { room, on } => {
                let named = || self.find(on).map(|its| its.key.clone());
                (self.views.server_of(room).or_else(named)).map(SharePlace::Room)
            }
        }
    }

    /// How the lists stand, as far as it's wanted.
    pub fn see(&self, wants: &Wants, features: &crate::features::Features) -> Seen {
        let views = &self.views;
        let asked = |key: &ComputerKey, part| self.find(key)?.asked.get(&part).copied();
        let computers = views.computers().into_iter();
        let computers = computers.map(|(key, name, reach)| {
            let known = self.find(&key);
            let session = known.and_then(|its| self.session_for_all(its.id, its.session));
            let offers = features.offered_in(session.map(|id| id.0)).offers;
            let has = |operation| {
                offers.of(phone_wire::services::PREFRONTAL, operation) == phone_feature::Offer::Yes
            };
            SeenComputer {
                machine: known.and_then(|its| its.machine.clone()),
                key,
                name,
                reach,
                reopen: has("ask.reopen"),
                park_closed: has("ask.keep_for_later"),
            }
        });
        let all_read = views.questions_are_read();
        let questions = wants.questions.iter().map(|wanted| {
            let (id, named) = (&wanted.id, &wanted.asked_by);
            let listed = views.listed_question(id);
            let fonso = listed.as_ref().and_then(|row| row.fonso.as_ref());
            let fonso = fonso.or(named.as_ref());
            let place = fonso.and_then(|fonso| views.place_of(fonso));
            SeenQuestion {
                id: id.clone(),
                all_read,
                fonso: fonso.and_then(|fonso| views.asker(fonso)),
                recipient: (wanted.recipient.as_ref()).and_then(|fonso| views.asker(fonso)),
                runs: place.map(|(computer, moves)| RunsOn { computer, moves }),
                listed,
            }
        });
        let approvals = wants.approvals.as_ref().and_then(|computer| {
            Some(SeenApprovals {
                cards: views.listed_approvals(computer)?,
                asked: self.find(computer)?.approvals_from,
                computer: computer.clone(),
            })
        });
        let fonsos = (wants.approvals.iter()).flat_map(|_| views.names_at_home());
        let fonsos = fonsos.map(|(id, name)| OwnFonso {
            agent_id: id.as_str().into(),
            name: name.to_string(),
        });
        let forgotten = wants.settled.iter().filter(|thing| {
            let (part, is_there) = match &thing.key {
                NeedsKey::Question(id) => (Part::Questions, views.has_question(id, thing.version)),
                NeedsKey::Approval(key) => {
                    (Part::Approvals, views.has_approval(key, thing.version))
                }
                NeedsKey::Feature(_) => return false,
            };
            let is_newer = asked(&thing.computer, part).is_some_and(|asked| asked > thing.ended);
            is_newer && !is_there
        });
        let asker = wants.asker.as_ref();
        Seen {
            face: asker.map(|asker| views.face(asker, phone_views::FaceIn::Sheet)),
            computers: computers.collect(),
            questions: questions.collect(),
            approvals,
            fonsos: fonsos.collect(),
            approval_places: wants
                .approvals
                .as_ref()
                .map(|_| views.approval_places())
                .unwrap_or_default(),
            notes: self.sees_notes(wants),
            places_asked: self.places_asked(),
            forgotten: forgotten.map(|thing| thing.key.clone()).collect(),
            chats: wants.chats.iter().map(|it| self.chat_of(it)).collect(),
            movers: (wants.movers.iter())
                .map(|it| (it.clone(), views.runs(it)))
                .collect(),
            places_from: (self.computers.iter())
                .filter(|its| its.session.is_some() && !wants.movers.is_empty())
                .map(|its| (its.key.clone(), asked(&its.key, Part::Places)))
                .collect(),
            places: wants.places.then(|| views.places()),
            names: wants.names.as_ref().map(|its| SeenNames {
                fonsos: views.known_fonsos().collect(),
                are_read: (its.computer.as_ref()).is_some_and(|its| views.fonsos_are_read(its)),
                face: (its.retired.as_ref())
                    .map(|fonso| views.face(fonso, phone_views::FaceIn::Sheet))
                    .unwrap_or_default(),
            }),
        }
    }

    /// Where this Fonso runs, by the last word of the computers.
    pub fn where_runs(&self, fonso: &FonsoId) -> Runs {
        self.views.runs(fonso)
    }

    /// The Fonsos that run on one of these computers and aren't on their way to another one.
    pub fn fonsos_on(&self, computers: &[ComputerKey]) -> impl Iterator<Item = &FonsoId> {
        self.views.settled_on(computers)
    }

    /// What this Fonso is called. `None` as long as no computer has named it.
    pub fn name_of_the_fonso(&self, fonso: &FonsoId) -> Option<String> {
        Some(self.views.asker(fonso)?.name?.to_string())
    }

    /// The Fonso of a room whose computer turns into text what is said there: the first one whose computer is there, or the first one that
    /// is on any computer of this phone.
    pub fn listener_in(&self, room: &RoomId) -> Option<FonsoId> {
        let is_on = |fonso: &&FonsoId| self.views.computer_of(fonso).is_some();
        let is_here = |fonso: &&FonsoId| {
            let on = self.views.computer_of(fonso);
            on.is_some_and(|on| self.session_with(&on).is_some())
        };
        let mut fonsos = self.views.fonsos_in(room).filter(is_on);
        let here = self.views.fonsos_in(room).find(is_here);
        here.or_else(|| fonsos.next()).cloned()
    }

    /// Where the chat of this Fonso is.
    pub fn chat_of(&self, fonso: &FonsoId) -> SeenChat {
        let chat = self.views.chat_of(fonso);
        let on = self.views.computer_of(fonso);
        let sleep = on
            .as_ref()
            .and_then(|on| {
                let its = self.find(on)?;
                (its.session.is_some() && its.session == its.fleet_from).then(|| {
                    match self.views.sleep_of(on, fonso) {
                        Some(phone_views::Quiet::Asleep) => Sleep::Person,
                        Some(phone_views::Quiet::AsleepForRestart) => Sleep::Restart,
                        _ => Sleep::No,
                    }
                })
            })
            .unwrap_or_default();
        SeenChat {
            place_was_read: chat != ChatOf::Unknown || self.views.has_read_chat_place(fonso),
            chat,
            on,
            sleep,
            fonso: fonso.clone(),
        }
    }

    /// The current failure, if the person has not seen it in the chat yet.
    pub(crate) fn unseen_failure(&self, fonso: &FonsoId) -> Option<Millis> {
        self.views.unseen_failure(fonso)
    }

    /// A computer says that this Fonso isn't where the lists have it. All of them say once more where it is, and the one that
    /// has it by the lists also which session it has there.
    pub fn place_is_old(&mut self, fonso: &FonsoId, now: Now) {
        let holder = self.views.computer_of(fonso);
        for computer in self.computers.iter().filter(|its| its.session.is_some()) {
            let places = Event::MustRead(computer.id, Thing::Places);
            self.events.push_back(places);
            if holder.as_ref() == Some(&computer.key) {
                let fleet = Event::MustRead(computer.id, Thing::Fleet);
                self.events.push_back(fleet);
            }
        }
        self.settle(now);
    }

    /// Every computer that is there has to say once more where the Fonsos are.
    pub fn places_are_old(&mut self, now: Now) {
        for computer in self.computers.iter().filter(|its| its.session.is_some()) {
            let places = Event::MustRead(computer.id, Thing::Places);
            self.events.push_back(places);
        }
        self.settle(now);
    }

    /// The Fonso that a tap of the app is about, if it's one that can move to another computer.
    pub fn fonso_of(&self, tap: &Tap) -> Option<FonsoId> {
        match tap {
            Tap::KeepForLater(tap) => {
                let question = self.views.listed_question(&tap.question.as_str().into())?;
                question.fonso
            }
            Tap::SetDnd(SetDnd { whom, .. }) | Tap::ClearDnd(ClearDnd { whom }) => match whom {
                Whom::Fonso(fonso) | Whom::Asleep(fonso) => Some(fonso.as_str().into()),
                Whom::All => None,
            },
            // The others are about a room, a chat or a computer, or they come from a page that knows it.
            _ => None,
        }
    }

    /// Whether the row of the bell or of the home page that a tap is about is still the one that the person saw.
    pub fn is_current(&self, row: &TappedRow, revision: u64) -> bool {
        match row {
            TappedRow::Fonso(fonso) => self.views.is_current(fonso, revision),
            // The page of a Fonso counts its own revisions.
            TappedRow::Need(key) => match &self.view {
                View::Fonso(fonso) => self.views.is_current_need_of(fonso, key, revision),
                View::Details(fonso) => self.views.is_current_need_in_history(fonso, key, revision),
                _ => self.views.is_current_need(key, revision),
            },
        }
    }

    /// Tells the keeper what the page that is shown needs beside what is always wanted.
    fn want(&mut self) {
        let boards = self.wanted_boards();
        let history = self.wanted_history();
        let room = self.wanted_room();
        let things: &[Thing] = match self.view {
            View::App
            | View::Home
            // It goes by what is always there.
            | View::Filter
            | View::Fonso(_)
            | View::Details(_)
            | View::Room(_)
            | View::Account
            | View::Chat
            | View::Commands
            | View::Step
            | View::Search
            | View::Permissions
            | View::Fields
            | View::Calls
            | View::Shortcuts
            | View::Record
            | View::Storage
            | View::Feature(_) => &[],
            View::Question => &[Thing::Questions],
            View::Approval => &[Thing::Approvals],
            View::Bell => &[Thing::Questions, Thing::Approvals],
            // Notes and documents are asked for by looks and fetches.
            View::Notes | View::Version | View::Document => &[],
            View::Rooms | View::Share { .. } => &[Thing::Rooms],
        };
        let wanted = self.computers.iter().flat_map(|computer| {
            things.iter().map(|thing| Wanted {
                computer: computer.id,
                thing: *thing,
                rank: Rank::OnScreen,
            })
        });
        let permissions = self.wanted_permissions();
        let pages = boards.into_iter().chain(history).chain(room);
        let wanted = wanted.chain(pages).chain(permissions).collect();
        self.events.push_back(Event::Wanted(wanted));
        self.catch_up_with_the_board();
    }

    fn find(&self, key: &ComputerKey) -> Option<&Computer> {
        self.computers.iter().find(|its| its.key == *key)
    }

    fn linked_computer(&self, id: ComputerId) -> Option<(ComputerKey, LinkId, SessionId)> {
        let computer = self.computers.iter().find(|its| its.id == id)?;
        Some((computer.key.clone(), computer.link?, computer.session?))
    }

    // What the work loop asks

    /// When [`tick`](Self::tick) is due.
    pub fn wake_at(&self) -> Option<Millis> {
        let keeper = self.linked.as_ref().and_then(|it| it.keeper.wake_at());
        let others = [
            self.views_wake_at,
            self.rests_at(),
            self.looks_beside_at(),
            self.histories.wake_at(),
            self.faces.wake_at(),
            self.permissions_wake_at(),
        ];
        keeper.into_iter().chain(others.into_iter().flatten()).min()
    }

    pub fn tick(&mut self, now: Now) {
        self.show(Input::Tick, now);
        self.comes_to_rest(now);
        self.look_beside(now);
        self.look_at_the_history_again(now);
        if self.faces.wake_at().is_some_and(|at| at <= now.steady) {
            self.faces.hears(PictureEvent::Tick);
        }
        self.permissions_tick(now);
        self.tell(Event::Tick, now);
    }

    pub fn has_news(&self, view: &ViewId) -> bool {
        self.news.contains(view)
    }

    pub fn take(&mut self, view: ViewId) -> Option<Batch> {
        self.news.retain(|news| *news != view);
        self.views.take(view)
    }

    /// The list of rooms, for a batch that comes in any case.
    pub fn take_rooms(&mut self) -> Batch {
        self.news.retain(|news| *news != ViewId::Rooms);
        self.views.take_rooms()
    }

    pub fn room_title(&self, room: &RoomId) -> Option<Arc<str>> {
        self.views.room_title(room)
    }

    /// The screen has lost this page.
    pub fn start_over(&mut self, view: ViewId) {
        self.views.start_over(view.clone());
        if !self.has_news(&view) {
            self.news.push(view);
        }
    }

    /// What has to be written since the last call. When a computer has to be forgotten, also where everything is.
    pub fn take_store_actions(&mut self) -> (Vec<StoreAction>, Option<Whereabouts>) {
        (std::mem::take(&mut self.store), self.whereabouts.take())
    }
}

/// The computer's time in an answer or a notice about approvals.
fn time_in(computer: ComputerId, body: &[u8], asked: Option<Millis>) -> Option<Fact> {
    Some(Fact::TimeIs {
        number: computer.0,
        served: phone_wire::read_served_time(body)?,
        asked,
    })
}

fn app_proof(proof: &phone_wire::OwnProof) -> phone_approval::AppProof {
    use phone_approval::AppProof;
    use phone_wire::ProofState;

    match (proof.session_proven, &proof.state) {
        (Some(true), _) => AppProof::Proven,
        (Some(false), _)
        | (None, ProofState::NoProof | ProofState::Refused | ProofState::Withdrawn) => {
            AppProof::NotProven
        }
        (None, _) => AppProof::NotKnown,
    }
}

fn part_of(thing: Thing) -> Option<Part> {
    match thing {
        Thing::Names => Some(Part::Names),
        Thing::Places => Some(Part::Places),
        Thing::Fleet => Some(Part::Fleet),
        Thing::Questions => Some(Part::Questions),
        Thing::Approvals => Some(Part::Approvals),
        Thing::Rooms => Some(Part::Rooms),
        // The page of a pairing shows it, and that one isn't made here.
        Thing::OwnProof => None,
        // No page ever does. They go into the file of the alerts, see `alerts`.
        Thing::SenderKeys => None,
        // It's of one Fonso and not of a whole computer.
        Thing::Board(_) | Thing::NextBoard(_) | Thing::Details(_) => None,
        // Several computers can have the same one.
        Thing::Room(_) => None,
        // Their page is made beside the others.
        Thing::Permissions => None,
    }
}

fn thing_of(part: Part) -> Thing {
    match part {
        Part::Names => Thing::Names,
        Part::Places => Thing::Places,
        Part::Fleet => Thing::Fleet,
        Part::Questions => Thing::Questions,
        Part::Approvals => Thing::Approvals,
        Part::Rooms => Thing::Rooms,
    }
}

#[cfg(test)]
mod proof_tests {
    use super::app_proof;
    use phone_approval::AppProof;
    use phone_wire::{OwnProof, ProofState};

    #[test]
    fn app_proof_prefers_the_session_result() {
        for (state, without_session_word) in [
            (ProofState::Accepted, AppProof::NotKnown),
            (ProofState::Waiting, AppProof::NotKnown),
            (ProofState::NoProof, AppProof::NotProven),
            (ProofState::Withdrawn, AppProof::NotProven),
            (ProofState::Refused, AppProof::NotProven),
        ] {
            let mut proof = OwnProof {
                state,
                reason: None,
                session_proven: None,
                vault_held: false,
            };
            assert_eq!(app_proof(&proof), without_session_word);
            proof.session_proven = Some(true);
            assert_eq!(app_proof(&proof), AppProof::Proven);
            proof.session_proven = Some(false);
            assert_eq!(app_proof(&proof), AppProof::NotProven);
        }
    }
}
