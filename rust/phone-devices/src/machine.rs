//! The state machine: what is known of the account's cards, the one open page, and the calls that are under way.

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use cortexkit_fed_client::approvals::{Answer, Card, P256PublicKey, PhoneRegistration};
use fed_core::rdv::approval_wire::fingerprint_code;
use zeroize::Zeroizing;

use crate::calls::{Call, SetUp};
use crate::cards;
use crate::code;
use crate::deletion::Deletions;
use crate::events::{Action, Button, Device, Event, KeyLook, Member, Now, Place, Tap};
use crate::facts::{
    About, Arrival, CardId, Doubt, Ended, Entry, How, Key, Kind, Line, SetUpLine, State, Version,
    Who, Yes,
};
use crate::limits::{AFTER_ITS_TIME, NEW};
use crate::notices::{Mark, Notice, Says};
use crate::private::{Private, Typed};
use crate::reading::Reads;
use crate::turn::Turn;

/// New devices, removals and links of two accounts. See the [crate] for how it's used.
pub struct Devices {
    pub(crate) turn: Turn,
    pub(crate) is_front: bool,
    pub(crate) target: Option<Target>,
    /// The event that began this visit to setup. Only a read begun since then can offer a request again.
    pub(crate) setup_since: Option<u64>,
    pub(crate) member: Option<Known>,
}

impl fmt::Debug for Devices {
    /// Cards are in here, so nothing is shown of it.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Devices").finish_non_exhaustive()
    }
}

/// Where a tap wants to go that the lists have to lead first.
pub(crate) struct Target {
    /// The card, if the tap named one. An alert names none.
    pub card: Option<CardId>,
    /// Setup can show a new-device request, but has no bell.
    pub for_setup: bool,
    /// The event of the tap. A list that was asked for before it may not have the news yet.
    pub since: u64,
    pub arrival: Arrival,
}

/// Everything that belongs to one membership. It's gone as a whole when the phone leaves the account.
pub(crate) struct Known {
    pub own_device: String,
    pub registration: Option<PhoneRegistration>,
    pub approval_public: Option<P256PublicKey>,
    pub key: Key,
    is_looking_at_key: bool,

    pub reads: Reads,
    /// The cards that wait.
    pub held: Vec<Held>,
    /// What waits and can't be read.
    pub unreadable: Vec<(Kind, Option<String>)>,
    /// The cards that have ended, as far as an older list could bring them back.
    pub ends: BTreeMap<CardId, End>,
    /// What notices have said about ends: the version and the state.
    pub said: BTreeMap<CardId, (u64, String)>,
    /// The highest version of each notice that was confirmed.
    seen: HashMap<String, u64>,
    /// The names of the account's devices, by the device's id and the fingerprint of both its keys.
    pub names: HashMap<(String, String), String>,

    /// What there is of a deletion of the account.
    pub deletions: Deletions,

    pub calls: Vec<Call>,
    pub set_up: Option<SetUp>,
    pub set_up_line: Option<SetUpLine>,
    pub open: Option<Open>,
    /// Since this event an alert of the account may be on the screen.
    pub alerts_since: Option<u64>,
}

/// A card that waits.
#[derive(Clone)]
pub(crate) struct Held {
    pub id: CardId,
    pub card: Card,
    /// The event since which this is known. An older list doesn't change it.
    pub as_of: u64,
    /// Nobody knows since that event what became of an answer to it.
    pub doubt: Option<(Unsure, u64)>,
    /// The lists were read for this time of its own.
    pub was_read_for: Option<i64>,
}

/// Why it isn't known how a card stands.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Unsure {
    MayHaveArrived,
    /// The same, and the account has said that it has stored the removal.
    IsStored,
    TookTooLong,
}

pub(crate) struct End {
    /// The event at which it was known.
    pub as_of: u64,
    /// The version of the card up to which it has ended.
    pub version: u64,
}

/// The open page.
pub(crate) struct Open {
    pub id: CardId,
    /// The card on the screen. It stays there when the request has ended.
    pub card: Card,
    pub is_unreadable: bool,
    pub ended: Option<Ended>,
    /// The field for the code is open, and this is what it holds. The text itself is never kept.
    pub field: Option<Entry>,
    pub line: Option<Line>,
    /// How often the request on the page has become another one.
    changes: u64,
    pub version: Version,
    since: i64,
    face: Option<Face>,
}

/// What can be read and tapped. As long as it's equal, the page's version stays.
#[derive(PartialEq)]
struct Face {
    changes: u64,
    state: u8,
    no: bool,
    yes: Yes,
}

impl Devices {
    /// Begins without an account. One of these is enough for the whole life of the app, and there mustn't be more: its numbers
    /// and versions are what keeps an old tap from a new page.
    pub fn new(now: Now) -> Self {
        Self {
            turn: Turn::new(now),
            is_front: false,
            target: None,
            setup_since: None,
            member: None,
        }
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the time at which it happened. A steady time earlier than the last
    /// one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        let turn = &mut self.turn;
        turn.now = Now {
            steady: turn.now.steady.max(now.steady),
            real: now.real,
        };
        turn.count += 1;
        turn.is_tick = matches!(event, Event::Tick);
        self.look_at_times();
        self.take(event);
        self.turn.wake = None;
        self.look_at_times();
        self.begin_reading();
        if let Some(known) = &mut self.member {
            known.finish(&mut self.turn);
        }
        std::mem::take(&mut self.turn.actions)
    }

    /// When [`Event::Tick`] is to be sent, unless something else happens before. `None` if there is nothing to wait for. Every
    /// call of [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<i64> {
        self.turn.wake
    }

    /// The visit waiting for this approval-key registration, if any.
    pub fn removal_waiting_for(
        &self,
        call: crate::CallId,
    ) -> Option<crate::account_removal::Correlation> {
        self.member
            .as_ref()?
            .set_up
            .as_ref()?
            .removal_waiting_for(call)
    }

    fn take(&mut self, event: Event) {
        match event {
            Event::SignedIn(member) => {
                self.forget();
                self.setup_since = Some(self.turn.count);
                self.turn.act(Action::LookAtKey);
                self.member = Some(Known::new(member, &self.turn));
                self.want(true);
                return;
            }
            Event::SignedOut => {
                self.forget();
                self.target = None;
                self.turn.act(Action::ForgetKey);
                return;
            }
            Event::Front => {
                self.is_front = true;
                if let Some(known) = &mut self.member {
                    known.may_have_alerts(&self.turn);
                    known.look_at_key_again(&mut self.turn);
                }
                self.want(false);
                return;
            }
            Event::Back => {
                self.is_front = false;
                return;
            }
            alert @ (Event::AlertTapped | Event::SetupAlertTapped) => {
                // After a cold start this can come before the store is open. The target waits for it.
                self.leave();
                self.target = Some(Target {
                    card: None,
                    for_setup: alert == Event::SetupAlertTapped,
                    since: self.turn.count,
                    arrival: Arrival::Checking,
                });
                if let Some(known) = &mut self.member {
                    known.may_have_alerts(&self.turn);
                }
                self.want(true);
                return;
            }
            Event::Close => {
                self.leave();
                return;
            }
            Event::Open(id) => {
                self.open(id);
                return;
            }
            Event::LookAgain => {
                if let Some(target) = &mut self.target {
                    target.since = self.turn.count;
                    target.arrival = Arrival::Checking;
                }
                self.want(true);
                return;
            }
            Event::SetupReturned => {
                self.setup_since = Some(self.turn.count);
                self.want(false);
                return;
            }
            Event::Connected => {
                self.want(false);
                return;
            }
            Event::BellOpened => {
                self.want_if_old();
                return;
            }
            Event::Read(number, Private(end), deletion) => {
                self.was_read(number, end, *deletion);
                return;
            }
            Event::Renewed(is_new) => {
                self.renewed(is_new);
                return;
            }
            _ => {}
        }
        let (Some(known), turn) = (&mut self.member, &mut self.turn) else {
            return;
        };
        match event {
            Event::Names(devices) => known.take_names(&devices),
            Event::Notice(notice) => known.notice(notice, turn),
            Event::AlertCame => {
                known.may_have_alerts(turn);
                known.reads.want(false);
            }
            Event::Tap(tap) => known.tap(tap, turn),
            Event::CloseField => {
                if let Some(open) = &mut known.open
                    && !known.calls.iter().any(|call| call.id == open.id)
                {
                    open.field = None;
                }
            }
            Event::Typed(version, text) => known.typed(version, &text),
            Event::Confirm(version) => known.confirm(version, turn),
            Event::CancelDeletion(id) => known.cancel_deletion(&id, turn),
            Event::DeletionAsked(view) => known.deletion_was_taken(*view, turn),
            Event::DeletionNoLongerPending(id, last) => {
                known.deletion_isnt_pending(&id, last.as_deref(), turn)
            }
            Event::DeletionSeen => known.deletions.end_was_seen(),
            Event::DeletionAnswered(call, end) => known.deletion_answered(call, end, turn),
            Event::SetUp => known.begin_set_up(turn),
            Event::SetUpForRemoval(correlation, register_again) => {
                known.begin_removal_set_up(correlation, register_again, turn);
            }
            Event::LeaveRemovalSetup(correlation) => known.leave_removal_set_up(correlation, turn),
            Event::LeaveSetUp => known.leave_set_up(false, turn),
            Event::KeyLooked(look) => known.key_looked(look),
            Event::KeyMade(call, end) => known.key_made(call, end, turn),
            Event::AskedToSign(call) => known.asked_to_sign(call, self.is_front, turn),
            Event::SigningOver(call) => known.signing_over(call, turn),
            Event::Signed(call, Private(end)) => known.signed(call, end, turn),
            Event::Answered(call, Private(end)) => known.answered(call, *end, turn),
            Event::Registered(call, end) => known.registered(call, end, turn),
            _ => {}
        }
    }

    fn want(&mut self, is_urgent: bool) {
        if let Some(known) = &mut self.member {
            known.reads.want(is_urgent);
        }
    }

    /// Reads for somebody who only looks. A list that has just come is good enough for that.
    fn want_if_old(&mut self) {
        if let Some(known) = &mut self.member
            && !known.reads.is_fresh(&self.turn)
        {
            known.reads.want(false);
        }
    }

    /// Drops the membership with everything that is open for it.
    fn forget(&mut self) {
        self.setup_since = None;
        if let Some(mut known) = self.member.take() {
            known.leave_page(&mut self.turn);
            known.drop_unsigned_set_up(&mut self.turn);
        }
    }

    /// The person has left the page.
    fn leave(&mut self) {
        self.target = None;
        if let Some(known) = &mut self.member {
            known.leave_page(&mut self.turn);
        }
    }

    fn open(&mut self, id: CardId) {
        let is_open = |known: &Known| known.open.as_ref().is_some_and(|open| open.id == id);
        if self.member.as_ref().is_some_and(is_open) {
            return;
        }
        self.leave();
        let since = self.turn.count;
        if let Some(known) = &mut self.member
            && !known.open_page(&id, &mut self.turn)
        {
            // The row was tapped just when the card went.
            self.target = Some(Target {
                card: Some(id),
                for_setup: false,
                since,
                arrival: Arrival::Checking,
            });
            self.want(true);
            return;
        }
        self.want_if_old();
    }

    /// Oldest live new-device request not excluded by the caller. The bell's ordering already
    /// puts requests of the same kind in order of when they were asked for.
    pub fn setup_request(&self, excludes: impl Fn(&CardId) -> bool) -> Option<&CardId> {
        if self.setup_since.is_some() {
            return None;
        }
        self.member.as_ref()?.setup_request(excludes)
    }

    /// Goes where a tap wanted to, now that a list is there that was asked for after it.
    pub(crate) fn arrive(&mut self, begun: u64) {
        let (Some(known), Some(target)) = (&mut self.member, &mut self.target) else {
            return;
        };
        if target.arrival == Arrival::NothingWaits || begun < target.since {
            return;
        }
        if target.for_setup {
            if let Some(id) = known.setup_request(|_| false).cloned()
                && known.open_page(&id, &mut self.turn)
            {
                self.target = None;
                self.turn.act(Action::Show(Place::SetupRequest(id)));
            } else if !known.reads.is_wished() {
                target.arrival = Arrival::NothingWaits;
            }
            return;
        }
        let rows = known.count_rows();
        let page = match &target.card {
            Some(card) => Some(card.clone()),
            None if rows == 1 => {
                let card = || known.held.first().map(|held| held.id.clone());
                known.deletions.waits().or_else(card)
            }
            None if rows == 0 => None,
            None => {
                self.target = None;
                self.turn.act(Action::Show(Place::Bell));
                return;
            }
        };
        match page {
            Some(id) if known.open_page(&id, &mut self.turn) => {
                self.target = None;
                self.turn.act(Action::Show(Place::Page(id)));
            }
            // The only row has no page.
            None if rows == 1 => {
                self.target = None;
                self.turn.act(Action::Show(Place::Bell));
            }
            // News have come while this list was on its way. They may be about the very request.
            _ if known.reads.is_wished() => target.arrival = Arrival::Checking,
            _ => target.arrival = Arrival::NothingWaits,
        }
    }

    pub(crate) fn could_not_arrive(&mut self) {
        if let Some(target) = &mut self.target
            && target.arrival == Arrival::Checking
        {
            target.arrival = Arrival::Failed;
        }
    }

    /// Everything that happens only because time has passed. In the back nothing does.
    fn look_at_times(&mut self) {
        if !self.is_front {
            return;
        }
        let Some(known) = &mut self.member else {
            return;
        };
        let turn = &mut self.turn;
        for held in &mut known.held {
            let at = cards::at(&held.card);
            // At this moment the line on the page changes, and a second later the lists are read.
            if turn.has_come_by_day(at)
                && turn.has_come_by_day(at.saturating_add(AFTER_ITS_TIME))
                && held.was_read_for != Some(at)
            {
                held.was_read_for = Some(at);
                known.reads.want(false);
            }
        }
        known.look_at_deletion(turn);
        known.end_overdue_calls(turn);
        if known.reads.is_reading_overdue(turn) {
            self.reading_failed();
        }
        if let Some(known) = &mut self.member
            && known.reads.is_renewal_overdue(&mut self.turn)
        {
            self.renewed(false);
        }
    }
}

impl Known {
    fn new(member: Member, turn: &Turn) -> Self {
        let mut seen = HashMap::new();
        for Mark { notice_id, version } in member.seen {
            let highest = seen.entry(notice_id).or_insert(version);
            *highest = version.max(*highest);
        }
        Self {
            // A phone that has joined anew has another key, or none.
            registration: member
                .registration
                .filter(|registration| registration.device_id == member.own_device),
            own_device: member.own_device,
            key: Key::NotLooked,
            approval_public: None,
            is_looking_at_key: true,
            reads: Reads::default(),
            held: Vec::new(),
            unreadable: Vec::new(),
            ends: BTreeMap::new(),
            said: BTreeMap::new(),
            seen,
            names: HashMap::new(),
            deletions: Deletions::with(member.deletion.map(|kept| *kept), turn),
            calls: Vec::new(),
            set_up: None,
            set_up_line: None,
            open: None,
            alerts_since: Some(turn.count),
        }
    }

    pub fn count_rows(&self) -> usize {
        self.held.len() + self.unreadable.len() + usize::from(self.deletions.waits().is_some())
    }

    pub fn has_cards(&self) -> bool {
        !self.held.is_empty() || !self.unreadable.is_empty()
    }

    pub fn held(&self, id: &CardId) -> Option<&Held> {
        self.held.iter().find(|held| held.id == *id)
    }

    fn may_have_alerts(&mut self, turn: &Turn) {
        self.alerts_since = Some(turn.count);
    }

    fn take_names(&mut self, devices: &[Device]) {
        self.names.clear();
        for device in devices {
            let (x25519, ed25519) = (&device.x25519_hex, &device.ed25519_hex);
            // A card names a replaced device by both of its keys, and a row of the list lends its name only to exactly that one.
            if let Ok((fingerprint, _)) =
                fingerprint_code("rendezvous", x25519, ed25519, Some(x25519))
                && let Some(name) = code::name(fed_core::pairing::display_safe(&device.name))
            {
                self.names.insert((x25519.clone(), fingerprint), name);
            }
        }
    }

    // ---- Notices ----

    fn notice(&mut self, notice: Notice, turn: &mut Turn) {
        let Notice { mark, id, says } = notice;
        let seen = self.seen.get(&mark.notice_id);
        if seen.is_some_and(|seen| *seen >= mark.version) {
            // The receipt was lost, or an old version was on its way. It's confirmed again and is no news.
            turn.act(Action::Confirm(mark));
            return;
        }
        let version = mark.version;
        let is_over = self
            .said
            .get(&id)
            .is_some_and(|(ended, _)| *ended >= version);
        self.seen.insert(mark.notice_id.clone(), version);
        turn.act(Action::Confirm(mark));
        self.reads.want(false);
        if id.kind == Kind::Deletion {
            return match says {
                Says::Deletes(view) => self.deletion_was_asked_for(*view, turn),
                Says::Ended(_) => self.deletion_was_cancelled(&id.id, version, turn),
                Says::Waits => {}
            };
        }
        if let Says::Ended(state) = says
            && !is_over
        {
            self.said.insert(id.clone(), (version, state));
            self.say_how(&id);
        }
    }

    /// A page that has ended without a word how, may have it now.
    fn say_how(&mut self, id: &CardId) {
        let Some(open) = self.open.as_ref().filter(|open| open.id == *id) else {
            return;
        };
        let how = self.how(id, cards::about(&open.card));
        if let Some(open) = &mut self.open {
            open.ended = match open.ended {
                // Nobody has answered it: its time has come, or a newer request has taken its place.
                Some(Ended::Elsewhere(None))
                    if matches!(how, Some(How::Superseded | How::Linked)) =>
                {
                    Some(Ended::Over(how))
                }
                Some(Ended::Elsewhere(None)) => Some(Ended::Elsewhere(how)),
                Some(Ended::Before(None)) => Some(Ended::Before(how)),
                Some(Ended::Over(None)) => Some(Ended::Over(how)),
                known => known,
            };
        }
    }

    /// The card on the open page isn't in the lists any more, and nothing of this phone has done it.
    pub fn is_gone(&mut self, turn: &Turn) {
        let Some(open) = &self.open else {
            return;
        };
        let how = self.how(&open.id, cards::about(&open.card));
        let ended = match how {
            Some(How::NotJoined | How::Kept | How::TokenKept | How::LinkStopped) => {
                Ended::Elsewhere(how)
            }
            // Nobody has answered: its time has come, or a newer request has taken its place.
            Some(How::Superseded | How::Linked) => Ended::Over(how),
            // After its own time it can have ended by itself, and before it only by somebody.
            _ if cards::at(&open.card) <= turn.now.real => Ended::Over(how),
            _ => Ended::Elsewhere(how),
        };
        self.end_page(ended);
    }

    pub fn end_page(&mut self, ended: Ended) {
        if let Some(open) = &mut self.open {
            open.ended = Some(ended);
            open.is_unreadable = false;
            open.field = None;
            open.line = None;
        }
    }

    /// How a card has ended, by the word of a notice.
    pub fn how(&self, id: &CardId, about: About) -> Option<How> {
        let (_, state) = self.said.get(id)?;
        cards::how(about, state)
    }

    // ---- The key ----

    fn look_at_key_again(&mut self, turn: &mut Turn) {
        // Whoever comes back may have set a screen lock meanwhile, or removed it.
        let may_differ = matches!(
            self.key,
            Key::NotLooked | Key::NoScreenLock | Key::NoFinger | Key::NoSensor | Key::ToSetUp
        );
        if may_differ && !self.is_looking_at_key && self.set_up.is_none() {
            self.is_looking_at_key = true;
            turn.act(Action::LookAtKey);
        }
    }

    fn key_looked(&mut self, look: KeyLook) {
        self.is_looking_at_key = false;
        // What the account has said about another key holds until the phone leaves it. And whoever is setting it up right now
        // knows more than an older look.
        if self.key == Key::Elsewhere || self.set_up.is_some() {
            return;
        }
        self.key = match (&self.registration, look) {
            (_, KeyLook::NotKnown) => return,
            (Some(registration), KeyLook::There(key))
                if registration.p256_pubkey_hex == key.to_hex() =>
            {
                self.approval_public = Some(key);
                Key::Ready
            }
            // The account knows a key that this phone doesn't have any more, and takes no other one.
            (Some(_), _) => Key::Elsewhere,
            (None, KeyLook::NoScreenLock) => Key::NoScreenLock,
            (None, KeyLook::NoFinger) => Key::NoFinger,
            (None, KeyLook::NoSensor) => Key::NoSensor,
            (None, KeyLook::There(_) | KeyLook::Gone) => Key::ToSetUp,
        };
    }

    // ---- The page ----

    /// Opens the page of a card. `false` if there's none.
    fn open_page(&mut self, id: &CardId, turn: &mut Turn) -> bool {
        if id.kind == Kind::Deletion {
            // Its facts are there all the time. Only the page of a card has to give way.
            let waits = self.deletions.waits().as_ref() == Some(id);
            if waits {
                self.leave_page(turn);
            }
            return waits;
        }
        let held = self.held(id).map(|held| &held.card);
        // While an answer is on its way, the lists may already be without the card.
        let sent = (self.calls.iter())
            .find(|call| call.id == *id)
            .map(|call| &call.card);
        let Some(card) = held.or(sent).cloned() else {
            return false;
        };
        self.leave_page(turn);
        self.open = Some(Open {
            id: id.clone(),
            card,
            is_unreadable: false,
            ended: None,
            field: None,
            line: None,
            changes: 0,
            version: Version(turn.number()),
            since: turn.now.steady,
            face: None,
        });
        true
    }

    fn setup_request(&self, excludes: impl Fn(&CardId) -> bool) -> Option<&CardId> {
        if self.deletions.waits().is_some() {
            return None;
        }
        self.held.iter().find_map(|held| {
            let id = &held.id;
            (id.kind == Kind::Device
                && !excludes(id)
                && held.doubt.is_none()
                && !self.calls.iter().any(|call| call.id == *id)
                && !self
                    .said
                    .get(id)
                    .is_some_and(|(version, _)| *version >= cards::version(&held.card)))
            .then_some(id)
        })
    }

    fn leave_page(&mut self, turn: &mut Turn) {
        if let Some(open) = self.open.take() {
            self.withdraw(&open.id, turn);
            self.leave_set_up(true, turn);
        }
    }

    /// Whether the person can have seen what this version shows.
    fn was_seen(&self, version: Version, turn: &Turn) -> bool {
        self.open.as_ref().is_some_and(|open| {
            open.version == version && turn.now.steady >= open.since.saturating_add(NEW)
        })
    }

    fn tap(&mut self, tap: Tap, turn: &mut Turn) {
        if !self.was_seen(tap.version, turn) {
            return;
        }
        let Some(open) = &self.open else {
            return;
        };
        let state = self.state(open);
        match tap.button {
            Button::No if matches!(state, State::Waiting | State::Typing(_)) => {
                self.answer(Answer::Cancel, turn);
            }
            Button::Yes if state == State::Waiting && self.yes(open) == Yes::Offered => {
                if let Some(open) = &mut self.open {
                    open.field = Some(Entry::Incomplete { missing: 12 });
                    open.line = None;
                }
            }
            _ => {}
        }
    }

    fn typed(&mut self, version: Version, text: &Typed) {
        let Some(open) = &self.open else {
            return;
        };
        if open.version != version || !matches!(self.state(open), State::Typing(_)) {
            return;
        }
        if let Some(open) = &mut self.open
            && let Some(digits) = cards::digits(&open.card)
        {
            let digits = Zeroizing::new(digits.to_owned());
            open.field = Some(code::compare(&text.0, &digits));
        }
    }

    fn confirm(&mut self, version: Version, turn: &mut Turn) {
        if self.was_seen(version, turn)
            && let Some(open) = &self.open
            && self.state(open) == State::Typing(Entry::Right)
            && self.yes(open) == Yes::Offered
        {
            self.answer(Answer::Approve, turn);
        }
    }

    pub fn state(&self, open: &Open) -> State {
        if let Some(ended) = open.ended {
            return State::Ended(ended);
        }
        if let Some(call) = self.calls.iter().find(|call| call.id == open.id) {
            return State::Answering {
                is_yes: call.answer == Answer::Approve,
                step: call.phase.step(),
            };
        }
        if open.is_unreadable {
            return State::Unreadable;
        }
        let doubt = self.held(&open.id).and_then(|held| held.doubt);
        match (doubt, open.field) {
            (Some((Unsure::TookTooLong, _)), _) => State::Unsure(Doubt::TookTooLong),
            (Some(_), _) => State::Unsure(Doubt::MayHaveArrived),
            (None, Some(entry)) => State::Typing(entry),
            (None, None) => State::Waiting,
        }
    }

    pub fn no(&self, open: &Open) -> bool {
        let is_over = matches!(
            self.state(open),
            State::Ended(_) | State::Unreadable | State::Unsure(_)
        );
        !is_over && self.key == Key::Ready
    }

    pub fn yes(&self, open: &Open) -> Yes {
        if matches!(
            self.state(open),
            State::Ended(_) | State::Unreadable | State::Unsure(_)
        ) {
            Yes::Over
        } else if !cards::can_be_approved(&open.card) {
            Yes::Never
        } else if self.key != Key::Ready {
            Yes::NotSetUp
        } else if cards::who(&open.card, &self.own_device) == Who::ThisPhone {
            Yes::ThisPhone
        } else if self.same_device_joins(&open.card) {
            Yes::SameDeviceJoins
        } else {
            Yes::Offered
        }
    }

    /// Whether this is a removal, and the device also wants to join with the same digits.
    ///
    /// A device that was in the account keeps its keys, so it has the same 12 digits when it joins again. The page of its
    /// removal shows them, and the page of its joining must not: then the person would type them from this phone, and nobody
    /// would have looked at the device.
    pub fn same_device_joins(&self, card: &Card) -> bool {
        let joining = (self.held.iter().map(|held| &held.card))
            .chain(self.calls.iter().map(|call| &call.card))
            .filter(|card| matches!(card, Card::Device(_)));
        matches!(card, Card::Removal(_))
            && cards::digits(card)
                .is_some_and(|own| { joining }.any(|joining| cards::digits(joining) == Some(own)))
    }

    /// Puts the newest card on the open page, and says so when it asks for something else than the one before.
    pub fn show_newest(&mut self, card: &Card, turn: &mut Turn) {
        let Some(open) = &mut self.open else {
            return;
        };
        if open.id != cards::id(card) {
            return;
        }
        let was_gone = open.ended.take().is_some() | std::mem::take(&mut open.is_unreadable);
        let has_changed = was_gone || !cards::same_request(&open.card, card);
        open.card = card.clone();
        if has_changed {
            open.changes += 1;
            open.field = None;
            open.line = Some(Line::RequestChanged);
            let id = open.id.clone();
            self.withdraw(&id, turn);
        }
    }

    /// Everything that follows from the rest: what isn't offered any more is closed, and the page gets a new version when
    /// something else can be read or tapped.
    fn finish(&mut self, turn: &mut Turn) {
        self.keep_deletion(turn);
        let Some(open) = &self.open else {
            return;
        };
        let (yes, no) = (self.yes(open), self.no(open));
        let id = open.id.clone();
        let is_refused = |call: &Call| match call.answer {
            Answer::Approve => yes != Yes::Offered,
            Answer::Cancel => !no,
        };
        if (self.calls.iter()).any(|call| call.id == id && is_refused(call)) {
            self.withdraw(&id, turn);
        }
        if yes != Yes::Offered
            && let Some(open) = &mut self.open
        {
            open.field = None;
        }
        let Some(open) = &self.open else {
            return;
        };
        let face = Face {
            changes: open.changes,
            state: match self.state(open) {
                State::Waiting => 0,
                State::Typing(_) => 1,
                State::Answering { .. } => 2,
                State::Unsure(_) => 3,
                State::Ended(_) => 4,
                State::Unreadable => 5,
            },
            no,
            yes,
        };
        if let Some(open) = &mut self.open
            && open.face.as_ref() != Some(&face)
        {
            if open.face.is_some() {
                open.version = Version(turn.number());
                open.since = turn.now.steady;
            }
            open.face = Some(face);
        }
    }
}
