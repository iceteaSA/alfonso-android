//! What one computer said last, and how a new answer or notice changes it.
//!
//! The rows go into a [`Computer`] of `phone-merge`, which is kept up to date beside this. Each function here says
//! whether anything has changed there. Most answers repeat the last one, and then nothing further has to be done.

use std::{
    collections::{BTreeSet, HashMap, HashSet},
    sync::Arc,
};

use phone_merge::{Computer, Directory, FonsoId, Millis, NameRow, Place, PlaceStatus, Read, Room};
use phone_rooms::{Making, RoomFacts};
use phone_wire::{
    ApprovalList, ApprovalRow, AskList, AskRow, Conditional, FleetIdentity, FleetList,
    FleetNoticeKind, FleetRow, Json, ListChanges, Presence, ReadMark, RoomList, Unexpected,
    Unreadable, read_approval_notice, read_approvals, read_ask_notice, read_asks,
    read_fleet_identity, read_fleet_notice, read_fleet_status, read_room_notice, read_rooms,
    read_where_many,
};
use serde_json::value::RawValue;

use crate::{
    bell::BellPart,
    disk::Pace,
    facts::{self, Facts, Move, NameFacts, Picture, Who},
    input::{Asked, NoticesRead, PairedComputer, Part, Reach},
    slot::Slot,
};

type HeldPlace = Place<Option<Arc<Move>>>;

/// An answer or a notice that can't be used at all, and why, in words that never quote it.
pub(crate) struct Garbled(pub String);

impl Garbled {
    /// The computer says that nothing has changed, but the reading named no answer that this could refer to.
    fn unchanged_since_nothing() -> Self {
        Self("unchanged, although the reading named nothing that this could refer to".to_owned())
    }

    fn without_body() -> Self {
        Self("an answer without a body".to_owned())
    }
}

impl From<Unexpected> for Garbled {
    fn from(why: Unexpected) -> Self {
        Self(why.reason().to_owned())
    }
}

pub(crate) struct Said {
    pub paired: PairedComputer,
    pub reach: Reach,
    /// When it has sent something the last time, by this phone's time of day.
    pub heard_at: Option<Millis>,
    /// It has sent something since the app was started or came back to the front.
    pub heard_since: bool,
    slots: [Slot; Part::ALL.len()],
    pub paces: [Pace; Part::ALL.len()],
    pub names: Option<Names>,
    places: Places,
    fleet: Fleet,
    notices_read: Option<ReadHere>,
    questions: Questions,
    approvals: ApprovalList,
    /// The approvals without a readable id. The list can't hold them, but they wait like all others.
    nameless_approvals: Vec<Unreadable>,
    rooms: RoomList,
    /// The lists for the bell whose last answer couldn't be read, in the order of [`BellPart`].
    unreadable: Vec<BellPart>,
    /// What was read of each row of a room, as long as the row stays the same.
    room_facts: HashMap<String, (Json, Arc<RoomFacts>)>,
    /// How often something has come of its rooms. The number says which of two words is the newer one.
    pub rooms_said: u64,
}

/// The Fonsos that the computer knows by name.
#[derive(Clone, PartialEq)]
pub(crate) struct Names {
    log_position: i64,
    token: Option<String>,
    pub rows: Vec<(FonsoId, Arc<Who>)>,
    /// Those whose row can't be read, and couldn't be before.
    broken: Vec<FonsoId>,
    /// The answer as it came, until it's on the disk.
    body: Body,
}

/// Bytes that don't count when two answers are compared.
#[derive(Clone, Default)]
struct Body(Vec<u8>);

impl PartialEq for Body {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

#[derive(Default)]
struct Places {
    /// The Fonsos that the last answer was asked about.
    asked: Option<BTreeSet<FonsoId>>,
    /// Those that the reading under way asks about.
    asking: BTreeSet<FonsoId>,
    /// The rows in which the computer says that it has a Fonso.
    claims: Arc<[HeldPlace]>,
    body: Vec<u8>,
}

#[derive(Default)]
struct Fleet {
    list: FleetList,
    /// Names the list held, if no notice has changed it since.
    token: Option<String>,
    /// The list is what the watch began with and all of its notices since, so the next one can be applied.
    follows: bool,
}

/// The notices that were all read on this phone, as long as the number of the computer may still count them.
#[derive(Clone, Copy)]
struct ReadHere {
    /// So many of those that it counts. `None` until it has said a number.
    less: Option<u64>,
    /// The computer has heard it when this many readings had begun anywhere. An answer to a later one knows of it.
    heard_after: Option<u64>,
}

#[derive(Default)]
struct Questions {
    list: AskList,
    /// As [`Said::nameless_approvals`].
    nameless: Vec<Unreadable>,
    /// What the computer had said about places before the list held was read.
    claims_before: Arc<[HeldPlace]>,
    /// The same for the reading under way.
    claims_before_open: Arc<[HeldPlace]>,
    /// A question names neither a Fonso nor a worker, so its session has to be looked up in the fleet.
    needs_sessions: bool,
}

impl Said {
    pub(crate) fn new(paired: PairedComputer) -> Self {
        Self {
            paired,
            reach: Reach::Connecting { last_answer: None },
            heard_at: None,
            heard_since: false,
            slots: Default::default(),
            paces: Default::default(),
            names: None,
            places: Places::default(),
            fleet: Fleet::default(),
            notices_read: None,
            questions: Questions::default(),
            approvals: ApprovalList::default(),
            nameless_approvals: Vec::new(),
            rooms: RoomList::default(),
            unreadable: Vec::new(),
            room_facts: HashMap::new(),
            rooms_said: 0,
        }
    }

    /// Notes whether the last answer about a part could be read. Returns whether the bell has to say something else now.
    pub(crate) fn was_readable(&mut self, part: Part, readable: bool) -> bool {
        let part = match part {
            Part::Questions => BellPart::Questions,
            Part::Approvals => BellPart::Approvals,
            Part::Names | Part::Places | Part::Fleet | Part::Rooms => return false,
        };
        let was_readable = !self.unreadable.contains(&part);
        if readable {
            self.unreadable.retain(|its| *its != part);
        } else if was_readable {
            self.unreadable.push(part);
            self.unreadable.sort_unstable();
        }
        was_readable != readable
    }

    /// See [`OneComputer::unreadable`](crate::computers::OneComputer::unreadable).
    pub(crate) fn unreadable(&self) -> &[BellPart] {
        &self.unreadable
    }

    pub(crate) fn slot(&mut self, part: Part) -> &mut Slot {
        &mut self.slots[part as usize]
    }

    fn slot_of(&self, part: Part) -> &Slot {
        &self.slots[part as usize]
    }

    /// Whether what runs on this computer is known from itself since the app was started, and not only from the disk.
    pub(crate) fn fleet_is_new(&self) -> bool {
        self.slot_of(Part::Fleet).answered()
    }

    /// A complete list that the watch is still keeping up to date.
    pub(crate) fn fleet_watch_has_list(&self) -> bool {
        self.fleet_is_new() && self.fleet.follows && self.fleet.list.is_read()
    }

    /// How many notices to the person are unread there, as far as the list is held that says it, and without those that were read here.
    pub(crate) fn unread_notices(&self) -> u64 {
        let less = self.notices_read.and_then(|read| read.less).unwrap_or(0);
        self.counted_notices().unwrap_or(0).saturating_sub(less)
    }

    /// The number of the computer itself.
    fn counted_notices(&self) -> Option<u64> {
        let list = Some(&self.fleet.list).filter(|list| list.is_read());
        list.and_then(FleetList::unread_notices)
    }

    /// The person has read all notices with one tap, or this has become of it. `last` is the number of the last reading begun anywhere.
    pub(crate) fn notices_were_read(&mut self, how: NoticesRead, last: u64) {
        match how {
            NoticesRead::Here => {
                self.notices_read = Some(ReadHere {
                    less: self.counted_notices(),
                    heard_after: None,
                });
            }
            NoticesRead::Heard => {
                if let Some(read) = &mut self.notices_read {
                    read.heard_after = Some(last);
                    // The watch may have said its new number before the answer, or never say one because as many are new as were read.
                    self.slot(Part::Fleet).need(last);
                }
            }
            NoticesRead::NotAtAll => self.notices_read = None,
        }
    }

    /// The computer may have said another number than `before`. When it has fallen, some of those that were read here aren't in it any more.
    fn notices_are_counted(&mut self, before: Option<u64>) {
        let now = self.counted_notices();
        if let Some(read) = &mut self.notices_read {
            read.less = match (read.less, now) {
                (None, now) => now,
                (Some(less), Some(now)) => {
                    let gone = before.unwrap_or(now).saturating_sub(now);
                    Some(less.saturating_sub(gone))
                }
                (less, None) => less,
            };
        }
    }

    /// The number that is held is newer than the word that all were read.
    fn number_knows_of_it(&mut self) {
        self.notices_read = None;
    }

    /// Whether it's known from itself since the app was started where it says that the Fonsos are.
    pub(crate) fn places_are_new(&self) -> bool {
        self.slot_of(Part::Places).answered()
    }

    /// Whether it has said since the start of the app who is there. Names from the disk are enough, see [`is_complete`](Self::is_complete).
    pub(crate) fn fonsos_are_read(&self) -> bool {
        self.names.is_some() && self.fleet_is_new() && self.places_are_new()
    }

    /// Whether everything that the order of the dock depends on is there.
    ///
    /// Names from the disk are enough. Their watch stays quiet while they're right, so after most starts the computer
    /// never answers them, and the dock would wait for nothing.
    pub(crate) fn is_complete(&self) -> bool {
        let parts = [Part::Places, Part::Fleet, Part::Questions, Part::Approvals];
        self.heard_since
            && self.names.is_some()
            && parts.iter().all(|part| self.slot_of(*part).answered())
            && !self.slot_of(Part::Questions).is_needed()
    }

    /// The parts that have to be read now.
    pub(crate) fn needed(&self) -> impl Iterator<Item = Part> {
        Part::ALL.into_iter().filter(|part| {
            let slot = self.slot_of(*part);
            let by_list = match part {
                Part::Names | Part::Places | Part::Fleet => false,
                Part::Questions => self.questions.list.must_be_read(),
                Part::Approvals => self.approvals.must_be_read(),
                Part::Rooms => self.rooms.must_be_read(),
            };
            slot.is_needed() || (by_list && slot.started())
        })
    }

    /// Begins a reading. Returns the mark of its list, if it has one, and what the call may name as held.
    pub(crate) fn begin(&mut self, part: Part, number: u64) -> (Option<ReadMark>, Option<String>) {
        self.slot(part).begin(number);
        match part {
            Part::Names => (None, self.names.as_ref().and_then(|its| its.token.clone())),
            Part::Places => (None, None),
            Part::Fleet => (None, self.fleet.token.clone()),
            Part::Questions => {
                self.questions.claims_before_open = self.places.claims.clone();
                (Some(self.questions.list.begin_read()), None)
            }
            Part::Approvals => {
                let held = self.approvals.revision().map(str::to_owned);
                (Some(self.approvals.begin_read()), held)
            }
            Part::Rooms => (Some(self.rooms.begin_read()), None),
        }
    }

    /// Notes which Fonsos the reading of places that has just begun asks about.
    pub(crate) fn asks_about(&mut self, fonsos: &BTreeSet<FonsoId>) {
        self.places.asking.clone_from(fonsos);
    }

    /// Whether the computer was asked about the places of all these Fonsos, or is just being asked.
    pub(crate) fn was_asked_about(&self, fonsos: &BTreeSet<FonsoId>) -> bool {
        if self.slot_of(Part::Places).open() {
            return fonsos.is_subset(&self.places.asking);
        }
        let asked = self.places.asked.as_ref();
        fonsos.is_empty() || asked.is_some_and(|asked| fonsos.is_subset(asked))
    }

    pub(crate) fn fail(&mut self, part: Part, asked: Asked, last: u64) {
        if !self.slot(part).awaits(asked.number) {
            return;
        }
        if let Some(mark) = asked.mark {
            match part {
                Part::Questions => self.questions.list.read_failed(mark),
                Part::Approvals => self.approvals.read_failed(mark),
                Part::Rooms => self.rooms.read_failed(mark),
                Part::Names | Part::Places | Part::Fleet => {}
            }
        }
        self.slot(part).fail(last);
    }

    /// Where to open the watch of a part again. To be asked for just before that.
    pub(crate) fn cursor(&mut self, part: Part) -> Option<Json> {
        match part {
            // The token names the rows held, whether they came from the computer just now or from the disk. A watch
            // opened with it stays quiet until something is different.
            Part::Names => {
                let token = self.names.as_ref()?.token.as_ref()?;
                serde_json::value::to_raw_value(token).ok().map(Json::from)
            }
            Part::Places => None,
            Part::Fleet => {
                // The new watch doesn't go on with a list of which only some parts have come.
                self.fleet.list.watch_opened();
                let cursor = self.fleet.list.cursor().filter(|_| self.fleet.follows);
                let cursor = cursor.and_then(|text| serde_json::value::to_raw_value(text).ok());
                self.fleet.follows = cursor.is_some();
                cursor.map(Json::from)
            }
            Part::Questions => self.questions.list.cursor().cloned(),
            Part::Approvals => self.approvals.cursor().cloned(),
            Part::Rooms => self.rooms.cursor().cloned(),
        }
    }

    /// Takes in the names from an answer. The directory in the merge isn't made here, because it also depends on what
    /// the other computers say; see [`directories`].
    fn take_names(&mut self, bytes: &[u8]) -> Result<bool, Garbled> {
        let FleetIdentity { reply, unreadable } = read_fleet_identity(bytes)?;
        let Presence::Present(agents) = reply.agents else {
            // Nothing has changed since the answer that is held. Without one, this says nothing.
            return if self.names.is_some() {
                Ok(false)
            } else {
                Err(Garbled::unchanged_since_nothing())
            };
        };
        let mut rows: Vec<(FonsoId, Arc<Who>)> = agents
            .iter()
            .map(|row| (row.agent_id.as_str().into(), Arc::new(facts::who(row))))
            .collect();
        let held: HashMap<&FonsoId, &Arc<Who>> = (self.names.iter())
            .flat_map(|names| &names.rows)
            .map(|(fonso, who)| (fonso, who))
            .collect();
        let mut broken = Vec::new();
        for id in unreadable.iter().filter_map(|row| row.id.as_deref()) {
            let fonso = FonsoId::from(id);
            match held.get(&fonso) {
                Some(who) => rows.push((fonso, Arc::clone(who))),
                None => broken.push(fonso),
            }
        }
        let names = Names {
            log_position: reply.log_position,
            token: Some(reply.token),
            rows,
            broken,
            body: Body(bytes.to_vec()),
        };
        let changed = self.names.as_ref() != Some(&names);
        if changed {
            self.names = Some(names);
        }
        Ok(changed)
    }

    fn take_places(
        &mut self,
        bodies: &[Vec<u8>],
        merge: &mut Computer<Facts>,
    ) -> Result<bool, Garbled> {
        if bodies.is_empty() {
            return Err(Garbled::without_body());
        }
        let mut rows = Vec::new();
        let mut unreadable = Vec::new();
        for body in bodies {
            let listed = read_where_many(body)?;
            rows.extend(
                listed
                    .rows
                    .iter()
                    .map(|row| facts::place(row, &self.paired.key)),
            );
            unreadable.extend(listed.unreadable.into_iter().filter_map(|row| row.id));
        }
        for id in unreadable {
            let held = (merge.places.iter().flatten()).find(|place| place.fonso.as_str() == id);
            rows.push(
                held.cloned()
                    .unwrap_or_else(|| facts::unreadable_place(&id)),
            );
        }
        let rows = Some(rows);
        if merge.places == rows {
            return Ok(false);
        }
        merge.places = rows;
        self.places.claims = (merge.places.iter().flatten())
            .filter(|place| claims(place))
            .cloned()
            .collect();
        self.places.body = joined(bodies);
        Ok(true)
    }

    /// Whether the computer says of a Fonso that it has it, and the questions held or on their way were asked for before
    /// that. They may lack those that came with the Fonso, and a watch doesn't bring them for sure.
    fn questions_are_older_than_claims(&self) -> bool {
        let before = if self.slot_of(Part::Questions).open() {
            &self.questions.claims_before_open
        } else if self.questions.list.is_read() {
            &self.questions.claims_before
        } else {
            return false;
        };
        let before: HashMap<&FonsoId, i64> = (before.iter())
            .map(|place| (&place.fonso, place.epoch))
            .collect();
        let is_new =
            |place: &HeldPlace| (before.get(&place.fonso)).is_none_or(|epoch| *epoch < place.epoch);
        self.places.claims.iter().any(is_new)
    }

    /// Gives the merge the rows of these Fonsos as they are now.
    fn show_fleet<'a>(
        &self,
        ids: impl IntoIterator<Item = &'a String>,
        merge: &mut Computer<Facts>,
    ) -> bool {
        if !self.fleet.list.is_read() {
            return false;
        }
        let mut changed = merge.running.is_none();
        let rows = merge.running.get_or_insert_default();
        for id in ids {
            let now = match self.fleet.list.rows().get(id) {
                Some(row) => Some(facts::run(row)),
                None => (self.fleet.list.unreadable().get(id)).map(|_| facts::unreadable_run(id)),
            };
            let place = rows.binary_search_by(|row| row.fonso.as_str().cmp(id));
            match (place, now) {
                (Ok(place), Some(now)) if rows[place] == now => {}
                (Ok(place), Some(now)) => {
                    rows[place] = now;
                    changed = true;
                }
                (Err(place), Some(now)) => {
                    rows.insert(place, now);
                    changed = true;
                }
                (Ok(place), None) => {
                    rows.remove(place);
                    changed = true;
                }
                (Err(_), None) => {}
            }
        }
        changed
    }

    fn show_questions(&mut self, merge: &mut Computer<Facts>) -> bool {
        if !self.questions.list.is_read() {
            return false;
        }
        let of_session: HashMap<&str, &FonsoId> = (merge.running.iter().flatten())
            .filter_map(|row| Some((row.carry.session.as_deref()?, &row.fonso)))
            .collect();
        let list = &self.questions.list;
        self.questions.needs_sessions = list
            .rows()
            .values()
            .any(|row| row.agent_id().is_none() && row.asker_session_id.is_some());
        let readable = list
            .rows()
            .values()
            .map(|row| facts::question(row, |session| of_session.get(session).copied().cloned()));
        let unreadable = list.unreadable().values().chain(&self.questions.nameless);
        let key = &self.paired.key;
        let unreadable = (unreadable.enumerate())
            .map(|(place, row)| facts::unreadable_question(row, key, place));
        let rows = readable.chain(unreadable).collect();
        let read = Some(Read::new(rows, Some(&self.questions.claims_before)));
        let changed = merge.questions != read;
        merge.questions = read;
        changed
    }

    /// The row of this Fonso as it's listed here, if it can be read.
    pub(crate) fn fleet_row(&self, fonso: &str) -> Option<Arc<FleetRow>> {
        self.fleet.list.rows().get(fonso).cloned()
    }

    /// The question with this id as it's listed here, if it can be read.
    pub(crate) fn question(&self, id: &str) -> Option<&AskRow> {
        self.questions.list.rows().get(id)
    }

    /// The approval with this id as it's listed here, if it can be read.
    pub(crate) fn approval(&self, id: &str) -> Option<&ApprovalRow> {
        self.approvals.rows().get(id)
    }

    /// Whether the list of questions or approvals is there as a whole, and nothing says that it's out of date.
    pub(crate) fn is_whole(&self, part: Part) -> bool {
        let (is_read, nameless) = match part {
            Part::Questions => (self.questions.list.is_read(), &self.questions.nameless),
            Part::Approvals => (self.approvals.is_read(), &self.nameless_approvals),
            _ => return false,
        };
        is_read && nameless.is_empty() && !self.is_wanted(part)
    }

    /// This part is just being read, or has to be.
    pub(crate) fn is_wanted(&self, part: Part) -> bool {
        self.slot_of(part).open() || self.needed().any(|its| its == part)
    }

    /// Whether a question is listed whose id nobody can read.
    pub(crate) fn has_a_nameless_question(&self) -> bool {
        !self.questions.nameless.is_empty()
    }

    pub(crate) fn questions_are_read(&self) -> bool {
        self.questions.list.is_read()
    }

    /// The approvals as they came, once all pages of the list are there.
    pub(crate) fn listed_approvals(&self) -> Option<Vec<Json>> {
        let list = &self.approvals;
        list.is_read().then(|| {
            let readable = list.rows().values().map(|row| &row.raw);
            let unreadable = list.unreadable().values().chain(&self.nameless_approvals);
            let all = readable.chain(unreadable.map(|row| &row.raw));
            all.cloned().collect()
        })
    }

    /// Gives the merge the approvals. Which of them have ended depends on the time of day.
    pub(crate) fn show_approvals(&self, merge: &mut Computer<Facts>, real: Millis) -> bool {
        if !self.approvals.is_read() {
            return false;
        }
        let readable = self.approvals.rows().values();
        let unreadable = (self.approvals.unreadable().values()).chain(&self.nameless_approvals);
        let rows = readable
            .filter_map(|row| facts::approval(row, real))
            .chain(
                (unreadable.enumerate()).map(|(place, row)| facts::unreadable_approval(row, place)),
            )
            .collect();
        let changed = merge.approvals.as_ref() != Some(&rows);
        merge.approvals = Some(rows);
        changed
    }

    /// Whether this computer has the room, as far as its list was read.
    pub(crate) fn has_room(&self, room: &phone_merge::RoomId) -> bool {
        (self.rooms.rows().values()).any(|row| row.id.as_str() == room.as_str())
    }

    /// The room as this computer lists it.
    pub(crate) fn room(&self, room: &phone_merge::RoomId) -> Option<&phone_wire::RoomRow> {
        self.rooms.rows().get(room.as_str())
    }

    /// Whether the list of rooms was read, now or before the start of the app.
    pub(crate) fn rooms_are_read(&self) -> bool {
        self.rooms.is_read()
    }

    /// Whether it was read since the start of the app.
    pub(crate) fn rooms_are_new(&self) -> bool {
        self.slot_of(Part::Rooms).answered()
    }

    /// How far this room goes here.
    pub(crate) fn head_of(&self, room: &phone_merge::RoomId) -> Option<u64> {
        let row = self.rooms.rows().get(room.as_str());
        row.map(|row| row.head_seq)
    }

    /// What its list says about this room.
    pub(crate) fn row_of(&self, room: &phone_merge::RoomId) -> Option<&Arc<RoomFacts>> {
        self.room_facts.get(room.as_str()).map(|(_, facts)| facts)
    }

    /// The rooms that are being made here.
    pub(crate) fn making(&self) -> impl Iterator<Item = Making> {
        let rows = self.rooms.pending().rows.iter();
        rows.filter_map(|row| Making::read(&self.paired.key, row.raw.get().as_bytes()).ok())
    }

    fn show_rooms(&mut self, merge: &mut Computer<Facts>) -> bool {
        if !self.rooms.is_read() {
            return false;
        }
        let mut old = std::mem::take(&mut self.room_facts);
        let mut rows = Vec::new();
        for row in self.rooms.rows().values() {
            let (raw, facts) = (old.remove(&row.id).filter(|(raw, _)| *raw == row.raw))
                .unwrap_or_else(|| (row.raw.clone(), facts::room(row.raw.get())));
            rows.push(Room {
                id: row.id.as_str().into(),
                head_seq: row.head_seq,
                last_activity: row.updated_at_ms,
                carry: facts.clone(),
            });
            self.room_facts.insert(row.id.clone(), (raw, facts));
        }
        let changed = merge.rooms.as_ref() != Some(&rows);
        merge.rooms = Some(rows);
        changed
    }

    /// Takes in a body from the disk. What can't be read there is as good as not there.
    pub(crate) fn restore(&mut self, part: Part, body: &[u8], merge: &mut Computer<Facts>) -> bool {
        let slot = self.slot_of(part);
        // A watch that has begun has a list of its own, and the one from the disk must not get in between.
        let is_watched = matches!(part, Part::Fleet | Part::Rooms);
        if slot.answered() || (is_watched && slot.started()) {
            return false;
        }
        match part {
            Part::Names => self.take_names(body).unwrap_or(false),
            Part::Places => {
                let bodies = parted(body);
                self.take_places(&bodies, merge).unwrap_or(false)
            }
            Part::Fleet => {
                let Ok(Conditional::Full(full)) = read_fleet_status(body) else {
                    return false;
                };
                let changes = self.fleet.list.replace(full);
                self.notices_are_counted(None);
                self.show_fleet(&changes.agents, merge)
            }
            Part::Rooms => {
                let Ok(rooms) = read_rooms(body) else {
                    return false;
                };
                self.rooms = rooms.into();
                self.show_rooms(merge)
            }
            Part::Questions | Part::Approvals => false,
        }
    }

    /// The reading that this part awaits has begun after the computer had heard that all notices were read.
    fn reads_after_all_were_read(&self, part: Part) -> bool {
        let heard = self.notices_read.and_then(|read| read.heard_after);
        part == Part::Fleet && heard.is_some_and(|after| self.slot_of(part).awaits_later(after))
    }

    /// Takes in the answer to the reading that the part awaits. `next` gets the page to ask for next, if the answer has
    /// more of them.
    pub(crate) fn answer(
        &mut self,
        part: Part,
        mark: Option<ReadMark>,
        bodies: &[Vec<u8>],
        now: Told<'_>,
        next: &mut Option<Json>,
    ) -> Result<bool, Garbled> {
        let Told { merge, real, last } = now;
        let body = bodies.first().ok_or_else(Garbled::without_body)?;
        let is_after_all_were_read = self.reads_after_all_were_read(part);
        let mark = || mark.ok_or_else(|| Garbled("a reading without a mark".to_owned()));
        let changed = match part {
            Part::Names => {
                let changed = self.take_names(body)?;
                if changed {
                    self.pace(part).touch();
                }
                changed
            }
            Part::Places => {
                let changed = self.take_places(bodies, merge)?;
                self.places.asked = Some(std::mem::take(&mut self.places.asking));
                if changed {
                    self.pace(part).touch();
                    if self.questions_are_older_than_claims() {
                        self.slot(Part::Questions).need(last);
                    }
                }
                changed
            }
            Part::Fleet => match read_fleet_status(body)? {
                Conditional::Unchanged if self.fleet.list.is_read() => false,
                Conditional::Unchanged => return Err(Garbled::unchanged_since_nothing()),
                Conditional::Full(full) => {
                    self.fleet.token.clone_from(&full.token);
                    self.fleet.follows = false;
                    self.change_fleet(merge, |list| list.replace(full))
                }
            },
            Part::Questions => {
                let changes = (self.questions.list).replace(mark()?, read_asks(body)?);
                self.questions.claims_before = self.questions.claims_before_open.clone();
                keep_nameless(&mut self.questions.nameless, changes);
                self.show_questions(merge)
            }
            Part::Approvals => {
                let (page, mark) = (read_approvals(body)?, mark()?);
                if page == Conditional::Unchanged && !self.approvals.may_be_unchanged(mark) {
                    return Err(Garbled::unchanged_since_nothing());
                }
                let changes = self.approvals.take_page(mark, page);
                *next = self.approvals.next_page().cloned();
                keep_nameless(&mut self.nameless_approvals, changes);
                self.show_approvals(merge, real)
            }
            Part::Rooms => {
                let rooms = read_rooms(body)?;
                let was_read = self.rooms.is_read();
                let changes = self.rooms.replace(mark()?, rooms);
                self.note_rooms(&changes, was_read);
                self.show_rooms(merge)
            }
        };
        if next.is_none() {
            self.slot(part).settle();
        }
        if is_after_all_were_read {
            self.number_knows_of_it();
        }
        Ok(changed)
    }

    /// Takes in what a watch has sent. A notice that can't be used is a lost one, and `garbled` gets the reason.
    pub(crate) fn notice(
        &mut self,
        part: Part,
        body: &[u8],
        now: Told<'_>,
        garbled: &mut Option<Garbled>,
    ) -> bool {
        let Told { merge, real, last } = now;
        self.slot(part).watched();
        match part {
            Part::Names | Part::Places => {
                self.slot(part).need(last);
                false
            }
            Part::Fleet => {
                let notice = (read_fleet_notice(body))
                    .map_err(|why| *garbled = Some(why.into()))
                    .ok();
                let kind = notice.as_ref().map(|notice| notice.kind());
                let follows = match kind {
                    Some(FleetNoticeKind::Resync) => true,
                    Some(FleetNoticeKind::Other(_)) => return false,
                    Some(FleetNoticeKind::Changes) => self.fleet.follows,
                    None => false,
                };
                self.fleet.follows = follows;
                let Some(notice) = notice.filter(|_| follows) else {
                    self.fleet.list.watch_opened();
                    self.slot(part).need(last);
                    return false;
                };
                self.fleet.token = None;
                let (mut whole, mut counts) = (false, false);
                let changed = self.change_fleet(merge, |list| {
                    let changes = list.apply(notice);
                    whole = changes.replaced;
                    counts = changes.unread_notices;
                    changes
                });
                let is_heard = (self.notices_read).is_some_and(|read| read.heard_after.is_some());
                if is_heard && (whole || counts) {
                    self.number_knows_of_it();
                }
                if whole {
                    self.slot(part).settle_by_watch();
                }
                changed
            }
            Part::Questions => {
                match read_ask_notice(body) {
                    Ok(notice) => {
                        *garbled = notice.unusable().map(|why| Garbled(why.to_owned()));
                        let changes = self.questions.list.apply(notice);
                        keep_nameless(&mut self.questions.nameless, changes);
                    }
                    Err(why) => {
                        *garbled = Some(why.into());
                        self.questions.list.notice_lost();
                    }
                }
                self.show_questions(merge)
            }
            Part::Approvals => {
                match read_approval_notice(body) {
                    Ok(notice) => {
                        let changes = self.approvals.apply(notice);
                        keep_nameless(&mut self.nameless_approvals, changes);
                    }
                    Err(why) => {
                        *garbled = Some(why.into());
                        self.approvals.notice_lost();
                    }
                }
                self.show_approvals(merge, real)
            }
            Part::Rooms => {
                match read_room_notice(body) {
                    Ok(notice) => {
                        *garbled = notice.unusable().map(|why| Garbled(why.to_owned()));
                        let changes = self.rooms.apply(notice);
                        self.note_rooms(&changes, true);
                    }
                    Err(why) => {
                        *garbled = Some(why.into());
                        self.rooms.notice_lost();
                    }
                }
                self.show_rooms(merge)
            }
        }
    }

    fn change_fleet(
        &mut self,
        merge: &mut Computer<Facts>,
        change: impl FnOnce(&mut FleetList) -> phone_wire::FleetChanges,
    ) -> bool {
        let was_read = self.fleet.list.is_read();
        let counted = self.counted_notices();
        let changes = change(&mut self.fleet.list);
        self.notices_are_counted(counted);
        if !changes.agents.is_empty() || changes.unread_notices || !was_read {
            self.pace(Part::Fleet).touch();
        }
        let changed = self.show_fleet(&changes.agents, merge);
        if changed && self.questions.needs_sessions {
            self.show_questions(merge);
        }
        changed
    }

    fn note_rooms(&mut self, changes: &ListChanges, was_read: bool) {
        if !changes.ids.is_empty() || changes.pending || !was_read {
            self.pace(Part::Rooms).touch();
        }
    }

    fn pace(&mut self, part: Part) -> &mut Pace {
        &mut self.paces[part as usize]
    }

    /// What belongs on the disk of a part, or `None` while there is nothing worth keeping.
    pub(crate) fn body(&mut self, part: Part) -> Option<Vec<u8>> {
        let body = match part {
            // Kept only until it's written, because it can be large.
            Part::Names => std::mem::take(&mut self.names.as_mut()?.body.0),
            Part::Places => std::mem::take(&mut self.places.body),
            Part::Fleet if self.fleet.list.is_read() => self.fleet.list.to_body(),
            Part::Rooms if self.rooms.is_read() => self.rooms.to_body(),
            Part::Fleet | Part::Rooms | Part::Questions | Part::Approvals => return None,
        };
        (!body.is_empty()).then_some(body)
    }
}

/// What an answer or a notice meets.
pub(crate) struct Told<'a> {
    /// The rows of the computer as the merge gets them.
    pub merge: &'a mut Computer<Facts>,
    /// The time of day.
    pub real: Millis,
    /// The number of the last reading begun anywhere.
    pub last: u64,
}

/// Whether this is a statement of the computer that it has the Fonso.
fn claims(place: &HeldPlace) -> bool {
    place.status == PlaceStatus::HeldHere && place.known && place.epoch >= 1
}

/// Keeps the rows without a readable id. A whole answer replaces them. Those of a notice are added, because it names
/// only what has changed, and a row that is there already is not added twice.
fn keep_nameless(held: &mut Vec<Unreadable>, changes: ListChanges) {
    if changes.replaced {
        *held = changes.nameless;
        return;
    }
    for row in changes.nameless {
        if held.iter().all(|other| other.raw != row.raw) {
            held.push(row);
        }
    }
}

/// Several bodies as one: a JSON list of them. A single one stays as it came.
fn joined(bodies: &[Vec<u8>]) -> Vec<u8> {
    match bodies {
        [body] => body.clone(),
        _ => [b"[".as_slice(), &bodies.join(&b','), b"]"].concat(),
    }
}

/// The bodies that [`joined`] has put together.
fn parted(body: &[u8]) -> Vec<Vec<u8>> {
    if let Ok(bodies) = serde_json::from_slice::<Vec<&RawValue>>(body) {
        let bodies = bodies.into_iter();
        return bodies.map(|body| body.get().as_bytes().to_vec()).collect();
    }
    vec![body.to_vec()]
}

/// Gives the merge the names that each computer knows, with the pictures.
///
/// A Fonso whose name no computer can say readably still is in the list. Otherwise it would vanish from the page, and
/// with it all that waits at it.
pub(crate) fn directories(said: &[Said], merge: &mut [Computer<Facts>]) {
    let all = || {
        said.iter().flat_map(|said| {
            let rows = said.names.iter().flat_map(|names| &names.rows);
            rows.map(|(fonso, who)| (&said.paired.key, fonso, who))
        })
    };
    let mut pictures: HashMap<(&FonsoId, &facts::Look), Vec<_>> = HashMap::new();
    for (computer, fonso, who) in all() {
        if let Some(look) = &who.picture {
            let computers = pictures.entry((fonso, look)).or_default();
            if computers.last() != Some(computer) {
                computers.push(computer.clone());
            }
        }
    }
    let pictures: HashMap<(&FonsoId, &facts::Look), Arc<Picture>> = pictures
        .into_iter()
        .map(|((fonso, look), computers)| {
            let picture = Picture {
                kind: look.kind.as_str().into(),
                version: look.version,
                fingerprint: look.fingerprint.as_str().into(),
                computers: computers.into(),
            };
            ((fonso, look), Arc::new(picture))
        })
        .collect();
    let named: HashSet<&FonsoId> = all().map(|(_, fonso, _)| fonso).collect();
    for (said, merge) in said.iter().zip(merge) {
        merge.directory = said.names.as_ref().map(|names| {
            let named_here = names.rows.iter().map(|(fonso, who)| NameRow {
                fonso: fonso.clone(),
                carry: NameFacts {
                    who: who.clone(),
                    picture: (who.picture.as_ref())
                        .and_then(|look| pictures.get(&(fonso, look)).cloned()),
                },
            });
            let nameless = (names.broken.iter())
                .filter(|fonso| !named.contains(fonso))
                .map(|fonso| NameRow {
                    fonso: fonso.clone(),
                    carry: NameFacts {
                        who: Arc::default(),
                        picture: None,
                    },
                });
            Directory {
                log_position: names.log_position,
                rows: named_here.chain(nameless).collect(),
            }
        });
    }
}
