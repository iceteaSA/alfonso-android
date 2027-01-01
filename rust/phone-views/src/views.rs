//! Puts everything together: takes in what happens, and keeps the pages up to date.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    mem,
    sync::Arc,
};

use alfonso_chat::clock::Zone;
use phone_board::Parked;
use phone_merge::{
    Computer, ComputerKey, Dock, DockEvent, DockView, FonsoId, FonsoRow, Known, Location, Memory,
    Merged, Millis, Need, QuestionId, QuestionRow, RoomId, SavedMemory, merge,
};
use phone_rooms::{Addresses, PostRow, RoomKind, RowKey};
use phone_wire::Json;
use phone_words::Named;

use crate::{
    bell::{self, BellFacts, NeedsKey, NeedsRow, OfTheAccount, WaitsKey},
    boards::{Around, Boards},
    computers::{self, Computers, OneComputer},
    details::{DetailsPage, Histories, HistoryAsk},
    disk::Pace,
    faces::{Face, FaceIn, Faces, Portraits, Portrayed},
    facts::{self, Facts},
    filter::{Filter, FilterFacts, FilterNews, FilterRow, FilterValue},
    fonso::{FonsoPage, Phone},
    home::{self, HomeFacts, HomeRow},
    input::{
        Asked, Begun, BellOrder, BoardAsked, DockCommand, Input, Now, Output, PairedComputer, Part,
        Reach, Saved, StoreAction, Unread, UnreadKind, ViewId, Whereabouts,
    },
    page::{Batch, Content, Page},
    room::{Around as AroundRoom, Beside, OpenRooms, PostNear},
    rooms::{self, RoomListFacts, Rooms},
    said::{Said, Told, directories},
    settled::Settled,
};

/// Approval questions already read for one computer, for a chat's wake rows.
pub type ApprovalGlances = Arc<[(String, approval_words::GlanceWords)]>;

/// What every paired computer said last, and the pages made of it.
///
/// See the [crate] for how it's used.
pub struct Views {
    language: phone_causes::Language,
    /// The paired computers in the order of pairing.
    pub(crate) said: Vec<Said>,
    /// The same computers in the same order, as the merge reads them.
    pub(crate) known: Known<Facts>,
    memory: Memory<Facts>,
    pub(crate) merged: Merged<Facts>,
    /// What the caller says was settled from this phone.
    pub(crate) settled: Settled,
    dock: Dock,
    filter: Filter,
    /// The page of the filter, while it's shown.
    filter_page: Option<Page<FilterRow, FilterFacts>>,
    /// As [`fonso_revision`](Self::fonso_revision).
    filter_revision: u64,
    account: OfTheAccount,
    at_features: Vec<WaitsKey>,
    review_seen: Option<Arc<crate::ReviewSeen>>,
    bell_order: BellOrder,
    /// See [`Saved::quiet`].
    pub(crate) quiet: BTreeSet<ComputerKey>,
    offline: bool,
    /// How many readings were begun, of all parts and computers together. A number never comes twice, so an answer to a
    /// computer that was unpaired and paired again can't be taken for a new one.
    begun: u64,
    home: Page<HomeRow, HomeFacts>,
    pauses: BTreeMap<FonsoId, home::PauseWords>,
    bell: Page<NeedsRow, BellFacts>,
    approval_glances: BTreeMap<ComputerKey, ApprovalGlances>,
    boards: Boards,
    /// The page of the Fonso that is shown.
    fonso: Option<FonsoPage>,
    histories: Histories,
    /// The page of the history that is shown.
    details: Option<DetailsPage>,
    /// As [`fonso_revision`](Self::fonso_revision).
    details_revision: u64,
    rooms: Rooms,
    room_reads_may_differ: bool,
    open_rooms: OpenRooms,
    /// As [`fonso_revision`](Self::fonso_revision), for the list and for all rooms.
    rooms_revision: u64,
    /// The questions that the person has put off. They change what a board says.
    parked: BTreeMap<QuestionId, Parked>,
    /// Counts the batches of all Fonsos' pages. So a page that is opened again never begins with an old revision.
    fonso_revision: u64,
    clock: Clock,
    on_disk: OnDisk,
    faces: Faces,
    /// How the person's messages stand, for the Fonsos that have some.
    unsent: HashMap<FonsoId, home::Unsent>,
    seen_failures: HashMap<FonsoId, Millis>,
    portraits: Portraits,
    /// How often they have changed.
    portraits_revision: u64,
}

/// Known places that media spending can be charged to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApprovalPlaces {
    /// Projects with a display name.
    pub projects: std::collections::BTreeMap<std::sync::Arc<str>, std::sync::Arc<str>>,
    /// Workspaces with a display name.
    pub workspaces: std::collections::BTreeMap<std::sync::Arc<str>, std::sync::Arc<str>>,
}

impl Views {
    /// What an existing approval reading can add to a wake row, without asking the computer again.
    pub fn approval_glances(&self, computer: &ComputerKey) -> ApprovalGlances {
        self.approval_glances
            .get(computer)
            .cloned()
            .unwrap_or_default()
    }

    /// Display names already known from the lists; nothing needs to be read to look up a name.
    pub fn approval_places(&self) -> ApprovalPlaces {
        self.filter.approval_places()
    }
}

/// What is on the disk beside the parts of the computers, or is about to be written.
struct OnDisk {
    memory: SavedMemory,
    memory_pace: Pace,
    dock: (Vec<FonsoId>, Option<FonsoId>),
    dock_pace: Pace,
    filter: BTreeSet<FilterValue>,
    bell_order: BellOrder,
    bell_pace: Pace,
}

/// The time of day between two moments at which the pages change by themselves.
#[derive(Clone, Copy)]
struct Clock {
    from: Millis,
    until: Millis,
}

impl Clock {
    /// The span around `real` in which none of the `moments` lies.
    fn around(real: Millis, moments: impl Iterator<Item = Millis>) -> Self {
        let mut clock = Self {
            from: Millis::MIN,
            until: Millis::MAX,
        };
        for moment in moments {
            if moment <= real {
                clock.from = clock.from.max(moment);
            } else {
                clock.until = clock.until.min(moment);
            }
        }
        clock
    }

    fn holds(&self, real: Millis) -> bool {
        self.from <= real && real < self.until
    }
}

/// What has to be made anew after an input.
#[derive(Default)]
struct Effect {
    merge: bool,
    pages: bool,
    /// Only the page of the Fonso.
    fonso: bool,
    /// Only the page of the history.
    details: bool,
    /// Fonsos have come or gone, or have other names.
    names: bool,
    dock: Option<DockEvent>,
}

impl Views {
    /// The pages after a start, before any computer is known. `saved` comes from the disk.
    pub fn new(saved: Saved) -> Self {
        let Saved {
            memory: saved_memory,
            dock,
            chosen,
            bell_order,
            filter,
            quiet,
        } = saved;
        let known = Known {
            computers: Vec::new(),
        };
        let memory = Memory::from_saved(saved_memory.clone());
        // The memory stays the one from the disk: what this merge returns has forgotten everything, because no computer
        // is paired yet.
        let (merged, _) = merge(&known, &memory);
        Self {
            language: Default::default(),
            said: Vec::new(),
            known,
            memory,
            merged,
            settled: Settled::default(),
            // A dock that was empty has only remembered whom to go back to.
            filter: Filter::new(filter.clone(), chosen.clone().filter(|_| !dock.is_empty())),
            filter_page: None,
            filter_revision: 0,
            dock: Dock::new(dock.clone(), chosen.clone()),
            at_features: Vec::new(),
            review_seen: None,
            account: OfTheAccount {
                waiting: 0,
                nothing_waits: true,
            },
            bell_order,
            quiet: quiet.into_iter().collect(),
            offline: false,
            begun: 0,
            home: Page::new(HomeFacts::default()),
            pauses: BTreeMap::new(),
            bell: Page::new(BellFacts::default()),
            approval_glances: BTreeMap::new(),
            boards: Boards::default(),
            fonso: None,
            histories: Histories::default(),
            details: None,
            details_revision: 0,
            rooms: Rooms::default(),
            room_reads_may_differ: false,
            open_rooms: OpenRooms::default(),
            rooms_revision: 0,
            parked: BTreeMap::new(),
            fonso_revision: 0,
            clock: Clock::around(0, std::iter::empty()),
            on_disk: OnDisk {
                memory: saved_memory,
                memory_pace: Pace::default(),
                dock: (dock, chosen),
                dock_pace: Pace::default(),
                filter,
                bell_order,
                bell_pace: Pace::default(),
            },
            faces: Faces::default(),
            unsent: HashMap::new(),
            seen_failures: HashMap::new(),
            portraits: Portraits::default(),
            portraits_revision: 0,
        }
    }

    /// Takes in one thing that has happened.
    ///
    /// It never fails. An answer that can't be read, or that nobody waits for any more, changes nothing. The first of the
    /// two is named in [`Output::unreadable`].
    pub fn handle(&mut self, input: Input, now: Now) -> Output {
        let mut output = Output::default();
        let leaving = input == Input::Leaving;
        let mut effect = self.take_in(input, now, &mut output);
        if !self.clock.holds(now.real) {
            for merge in &mut self.known.computers {
                // A ticking clock can change whether a row counts, not what the card safely says.
                for approval in merge.approvals.iter_mut().flatten() {
                    let counts = !facts::has_ended(&approval.carry, now.real);
                    effect.merge |= approval.counts != counts;
                    approval.counts = counts;
                }
            }
            effect.pages = true;
        }
        if effect.merge {
            self.merge();
            effect.pages = true;
            let fonsos = self.merged.fonsos.iter();
            (self.boards).set_holders(fonsos.map(|row| (&row.fonso, holder(row))), self.begun);
            if let Some(page) = &mut self.details {
                let holder = holder_of(&self.merged.fonsos, &page.fonso);
                page.is_stale |= self.histories.set_holder(&page.fonso, holder.as_ref());
            }
            self.filter_follows();
            let put_off = self.merged.questions.iter().filter(|row| row.carry.kept);
            let since = |row: &QuestionRow<Facts>| Parked {
                since: row.carry.kept_since,
            };
            let parked = put_off
                .map(|row| (row.question.clone(), since(row)))
                .collect();
            if self.parked != parked {
                self.parked = parked;
                self.lanes_are_stale();
            }
        }
        if effect.names {
            self.names_are_others();
            self.open_rooms.is_stale(false);
            if let Some(page) = &mut self.details {
                page.is_stale = true;
            }
        }
        self.follow_the_rooms(now);
        if self.rooms.is_stale {
            output
                .read
                .extend(self.rooms.tell_again(&self.merged.rooms));
        }
        self.make_rooms(now);
        let dock_is_due = self.dock.wake_at().is_some_and(|at| at <= now.steady);
        if effect.merge || dock_is_due || effect.dock.is_some() {
            let event = effect.dock.unwrap_or(DockEvent::Rows);
            let chosen = self.dock.chosen().cloned();
            if let DockEvent::Chosen(fonso) = &event {
                self.invite(fonso);
            }
            let view = self.dock_view();
            let order = self.dock.handle(event, &view, now.steady);
            self.look_after_the_guest();
            if order.is_some() || self.dock.chosen() != chosen.as_ref() {
                effect.pages = true;
            }
        }
        if effect.pages {
            self.make_pages(now.real);
        } else {
            self.home
                .change_facts(|facts| facts.rooms_name_you = self.rooms.has_dot());
        }
        if effect.pages || effect.fonso || self.fonso.as_ref().is_some_and(|page| page.is_due(now))
        {
            self.make_fonso_page(now);
        }
        let is_due = |page: &DetailsPage| page.is_due(now) || page.is_stale;
        if effect.pages || effect.details || self.details.as_ref().is_some_and(is_due) {
            self.make_details_page(now);
        }
        if effect.pages || effect.fonso || effect.details {
            self.look_who_is_shown(now.real);
        }
        self.boards
            .tidy(self.fonso.as_ref().map(|page| &page.fonso));

        self.write(now, leaving, &mut output.store);
        for said in &self.said {
            let key = &said.paired.key;
            output
                .read_anew
                .extend(said.needed().map(|part| (key.clone(), part)));
        }
        if self.home.has_news() {
            output.changed.push(ViewId::Home);
        }
        if self.bell.has_news() {
            output.changed.push(ViewId::NeedsYou);
        }
        if self.filter_page.as_ref().is_some_and(Page::has_news) {
            output.changed.push(ViewId::Filter);
        }
        if let Some(page) = self.fonso.as_ref().filter(|page| page.has_news()) {
            output.changed.push(ViewId::Fonso(page.fonso.clone()));
        }
        if let Some(page) = self.details.as_ref().filter(|page| page.has_news()) {
            output.changed.push(ViewId::Details(page.fonso.clone()));
        }
        if self.rooms.has_news() {
            output.changed.push(ViewId::Rooms);
        }
        if let Some(room) = self
            .open_rooms
            .shown()
            .filter(|_| self.open_rooms.has_news())
        {
            output.changed.push(ViewId::Room(room.clone()));
        }
        output.wake_at = self.wake_at(now);
        output
    }

    /// The Shells offer can change without a new history answer. Returns the view if its facts changed.
    pub fn set_shells_offered(&mut self, offered: Option<bool>) -> Option<ViewId> {
        let page = self.details.as_mut()?;
        page.set_shells_offered(offered)
            .then(|| ViewId::Details(page.fonso.clone()))
    }

    /// Who answered the history that still stands on the open page.
    pub fn details_cause_computer(&self) -> Option<&ComputerKey> {
        self.histories.read_from(&self.details.as_ref()?.fonso)
    }

    /// Refreshes the words and destinations for failed work when facts outside the history change.
    pub fn set_details_cause_options(
        &mut self,
        computer: ComputerKey,
        app_version: std::sync::Arc<str>,
        clock_ahead: Option<Millis>,
        may_install: bool,
        now: Now,
    ) -> Option<ViewId> {
        let page = self.details.as_mut()?;
        let options = crate::details::CauseOptions {
            computer: Some(computer),
            app_version,
            clock_ahead,
            may_install,
        };
        if page.cause_options == options {
            return None;
        }
        page.cause_options = options;
        page.is_stale = true;
        self.make_details_page(now);
        let page = self.details.as_ref()?;
        page.has_news().then(|| ViewId::Details(page.fonso.clone()))
    }

    /// What is new on a page since the last call, or `None`. The steps lead from the page as it was then to the page as
    /// it is now, whatever has happened in between.
    ///
    /// Call it only when the screen can take the batch: it counts as shown from then on.
    pub fn take(&mut self, view: ViewId) -> Option<Batch> {
        let (revision, content) = match &view {
            ViewId::Home => {
                let (revision, rows, facts) = self.home.take()?;
                (revision, Content::Home(rows, facts))
            }
            ViewId::NeedsYou => {
                let (revision, rows, facts) = self.bell.take()?;
                (revision, Content::NeedsYou(rows, facts))
            }
            ViewId::Filter => {
                let page = self.filter_page.as_mut().filter(|page| page.has_news())?;
                self.filter_revision += 1;
                let (rows, facts) = page.take_as(self.filter_revision);
                let news = FilterNews { rows, facts };
                (self.filter_revision, Content::Filter(news))
            }
            ViewId::Fonso(fonso) => {
                let page = self.fonso.as_mut();
                let page = page.filter(|page| page.fonso == *fonso && page.has_news())?;
                self.fonso_revision += 1;
                let news = page.take(self.fonso_revision);
                (self.fonso_revision, Content::Fonso(Box::new(news)))
            }
            ViewId::Details(fonso) => {
                let page = self.details.as_mut();
                let page = page.filter(|page| page.fonso == *fonso && page.has_news())?;
                self.details_revision += 1;
                let news = page.take(self.details_revision);
                (self.details_revision, Content::Details(Box::new(news)))
            }
            ViewId::Rooms => {
                if !self.rooms.has_news() {
                    return None;
                }
                return Some(self.take_rooms());
            }
            ViewId::Room(room) => {
                let news = self.open_rooms.take(room, self.rooms_revision + 1)?;
                self.rooms_revision += 1;
                (self.rooms_revision, Content::Room(Box::new(news)))
            }
        };
        Some(Batch {
            view,
            revision,
            content,
        })
    }

    /// The number for a batch beside those of [`take`](Self::take) that belongs to the page of a room.
    pub fn next_revision_of_a_room(&mut self) -> u64 {
        self.rooms_revision += 1;
        self.rooms_revision
    }

    /// The same for the list of rooms, also when nothing in it is new: what is on its way to the rooms stands beside it, and
    /// that is known elsewhere.
    pub fn take_rooms(&mut self) -> Batch {
        self.rooms_revision += 1;
        Batch {
            view: ViewId::Rooms,
            revision: self.rooms_revision,
            content: Content::Rooms(self.rooms.take(self.rooms_revision)),
        }
    }

    /// Makes the next batch of a page carry all of its rows, for a screen that has lost them.
    pub fn start_over(&mut self, view: ViewId) {
        match view {
            ViewId::Home => self.home.start_over(),
            ViewId::NeedsYou => self.bell.start_over(),
            ViewId::Filter => {
                if let Some(page) = &mut self.filter_page {
                    page.start_over();
                }
            }
            ViewId::Fonso(fonso) => {
                if let Some(page) = self.fonso.as_mut().filter(|page| page.fonso == fonso) {
                    page.start_over();
                }
            }
            ViewId::Details(fonso) => {
                if let Some(page) = self.details.as_mut().filter(|page| page.fonso == fonso) {
                    page.start_over();
                }
            }
            ViewId::Rooms => self.rooms.start_over(),
            ViewId::Room(room) => self.open_rooms.start_over(&room),
        }
    }

    /// Whether the row of a Fonso on the home page is still what the person saw when the page was at `revision`.
    ///
    /// It isn't if the row has changed since, also when the screen hasn't got the change yet. A change of another row
    /// doesn't count, and neither does another place in the dock or another face.
    pub fn is_current(&self, fonso: &FonsoId, revision: u64) -> bool {
        self.home.is_current(fonso, revision)
    }

    /// The same as [`is_current`](Self::is_current) for a row of the bell.
    pub fn is_current_need(&self, key: &NeedsKey, revision: u64) -> bool {
        self.bell.is_current(key, revision)
    }

    /// The same for a question or an approval on the page of a Fonso, which has revisions of its own. `false` when another
    /// page is shown by now.
    pub fn is_current_need_of(&self, fonso: &FonsoId, key: &NeedsKey, revision: u64) -> bool {
        let page = self.fonso.as_ref().filter(|page| page.fonso == *fonso);
        page.is_some_and(|page| page.needs().is_current(key, revision))
    }

    /// The same for one on the page of a Fonso's history.
    pub fn is_current_need_in_history(
        &self,
        fonso: &FonsoId,
        key: &NeedsKey,
        revision: u64,
    ) -> bool {
        let page = self.details.as_ref().filter(|page| page.fonso == *fonso);
        page.is_some_and(|page| page.needs().is_current(key, revision))
    }

    /// The question for the newest page of a Fonso's history, to the computer that has it. `None` while one is on its way
    /// that will do, and for a Fonso whose history wasn't shown.
    pub fn newest_history(
        &mut self,
        computer: &ComputerKey,
        fonso: &FonsoId,
        now: Now,
    ) -> Option<HistoryAsk> {
        if let Some(page) = self.details.as_mut().filter(|page| page.fonso == *fonso) {
            page.is_stale = true;
        }
        (self.histories).newest(fonso, computer, &self.merged.fonsos, now)
    }

    /// The pieces of work of this Fonso that the page of its history could show a card of, by their ids, as far as they were read. It's the
    /// same piece as long as they are the same. `None` when nothing is held of that history.
    pub fn works_of(&self, fonso: &FonsoId) -> Option<&std::sync::Arc<BTreeSet<String>>> {
        self.histories.works(fonso)
    }

    /// The question for the newest page of this history, because somebody needs [`works_of`](Self::works_of) while the page isn't shown. It's
    /// the page's own question, so the page has its answer, too. `None` when nobody has the Fonso, and for a minute
    /// after the last reading, also when that one failed.
    pub fn ask_for_the_works(&mut self, fonso: &FonsoId, now: Now) -> Option<HistoryAsk> {
        let computer = self.computer_of(fonso)?;
        (self.histories).for_the_works(fonso, &computer, &self.merged.fonsos, now)
    }

    /// All rooms that have to be read and watched: the one that is shown, and those that were left a moment ago.
    pub fn open_rooms(&self) -> impl Iterator<Item = &RoomId> {
        self.open_rooms.open()
    }

    /// The computer that an open room is read from, and that gets the person's posts. `None` while no paired computer is known
    /// to have it.
    pub fn computer_of_room(&self, room: &RoomId) -> Option<&ComputerKey> {
        self.open_rooms.computer_of(room)
    }

    /// The room that is shown, for whoever changes it: who is in it, and what of the person's changes waits there. It's the same piece as
    /// long as nothing in it has changed. `None` while no room is shown, or nobody has said anything of it.
    pub fn whole_room(&self) -> Option<&std::sync::Arc<phone_rooms::OpenRoom>> {
        self.open_rooms.whole()
    }

    /// The open room's own title, or the one the list has read for it.
    pub fn room_title(&self, room: &RoomId) -> Option<std::sync::Arc<str>> {
        self.open_rooms
            .whole()
            .filter(|_| self.open_rooms.shown() == Some(room))
            .and_then(|whole| whole.title.clone())
            .or_else(|| {
                self.rooms
                    .listed(room)
                    .and_then(|listed| listed.title.clone())
            })
    }

    /// Why nothing newer comes of the shown room although its computer answers, see
    /// [`RoomPageFacts::trouble`](crate::RoomPageFacts::trouble).
    pub fn room_trouble(&self) -> Option<crate::BoardTrouble> {
        self.open_rooms.trouble()
    }

    /// The work whose card is shown in this Fonso's details.
    pub fn open_work(&self, fonso: &FonsoId) -> Option<&crate::WorkCard> {
        self.details
            .as_ref()
            .filter(|page| &page.fonso == fonso)?
            .open_work()
    }

    /// Where the current work card was read. A move can leave the old words on screen while the new computer is being asked.
    pub fn computer_of_open_work(&self, fonso: &FonsoId) -> Option<ComputerKey> {
        self.computer_of(fonso)
            .filter(|computer| self.histories.still_reads_from(fonso, computer))
    }

    /// Whether an open room needs another watch than the one it has, and whether it has a question.
    pub fn room_needs(&self, room: &RoomId) -> (bool, bool) {
        self.open_rooms.needs(room)
    }

    /// The watch of a room, to be asked for just before it's opened. `None` while nobody knows from where to watch.
    pub fn watch_room(&mut self, room: &RoomId) -> Option<phone_rooms::Ask> {
        let head = self.head_of(room);
        self.open_rooms.watch(room, head)
    }

    /// The next question of a room, to be asked for just before it's sent. When it has none and no watch either, it's the
    /// question for what has come since.
    pub fn read_room(&mut self, room: &RoomId) -> Option<phone_rooms::Ask> {
        self.open_rooms.read(room)
    }

    /// The question that follows from the last answer.
    pub fn read_room_on(&mut self, room: &RoomId) -> Option<phone_rooms::Ask> {
        self.open_rooms.read_on(room)
    }

    /// How far an open room goes by the list of its own computer, and which word of that list it was.
    fn head_of(&self, room: &RoomId) -> Option<(u64, u64)> {
        let said = &self.said[self.index_of(self.open_rooms.computer_of(room)?)?];
        Some((said.head_of(room)?, said.rooms_said))
    }

    /// Finds the computer for each open room.
    fn follow_the_rooms(&mut self, now: Now) {
        let (said, merged, rooms) = (&self.said, &self.merged, &self.rooms);
        let answers = |key: &ComputerKey| {
            let computer = said.iter().find(|said| said.paired.key == *key);
            computer.is_some_and(|its| rooms::answers(its.reach))
        };
        let around = |id: &RoomId, computer: Option<&ComputerKey>| {
            let row = merged.rooms.iter().find(|row| row.room == *id);
            let its = computer.and_then(|key| said.iter().find(|said| said.paired.key == *key));
            AroundRoom {
                listed: row.map(|row| (&row.computer, row.head_seq, answers(&row.computer))),
                unread: row.and_then(|row| rooms.unread(row)),
                reach: its.map(|said| said.reach),
                has_lost_it: its.is_some_and(|its| its.rooms_are_read() && !its.has_room(id)),
                its_head: its.and_then(|its| Some((its.head_of(id)?, its.rooms_said))),
                its_row: its.and_then(|its| its.row_of(id)).map(|row| &**row),
            }
        };
        self.open_rooms.follow(around, now);
    }

    /// Makes the list of rooms and the room that is shown, as far as they're others now.
    fn make_rooms(&mut self, now: Now) {
        if self.rooms.is_stale {
            self.open_rooms.is_stale(false);
            self.room_reads_may_differ = true;
        }
        let is_due = self.open_rooms.is_due(now);
        let reaches: Vec<bool> = (self.said.iter())
            .map(|said| rooms::answers(said.reach) && said.rooms_are_new())
            .collect();
        let facts = RoomListFacts {
            is_read: self.said.iter().any(Said::rooms_are_read),
            is_whole: !reaches.is_empty() && reaches.iter().all(|answers| *answers),
            may_come: (self.said.iter()).any(|said| {
                matches!(
                    said.reach,
                    Reach::Answering | Reach::Connecting { .. } | Reach::Updating
                )
            }),
        };
        if !self.rooms.is_stale && !is_due {
            return self.rooms.set_facts(facts);
        }
        let computers = computers_of(&self.said, &self.known, &self.quiet);
        let making = self.said.iter().flat_map(Said::making);
        (self.rooms).make(&self.merged.rooms, making, &computers, facts);
        if !self.open_rooms.is_due(now) {
            return;
        }
        let names: HashMap<&FonsoId, &std::sync::Arc<str>> = (self.merged.fonsos.iter())
            .filter_map(|row| Some((&row.fonso, row.name.who.name.as_ref()?)))
            .collect();
        let shown = self.open_rooms.shown().cloned();
        let on = shown
            .as_ref()
            .and_then(|room| self.open_rooms.computer_of(room));
        let on = on.and_then(|key| computers.find(key));
        let beside = Beside {
            name: &|fonso| names.get(fonso).map(|name| std::sync::Arc::clone(name)),
            listed: shown.as_ref().and_then(|room| self.rooms.listed(room)),
            computer_name: on.map(|on| on.name.clone()),
            reach: on.map(|on| on.reach),
            faces: &self.faces,
        };
        self.open_rooms.make(&beside, now);
    }

    /// Read positions the room list has just reported, independent of which room is open.
    pub fn take_rooms_read(&mut self) -> Vec<(RoomId, u64)> {
        if !std::mem::take(&mut self.room_reads_may_differ) {
            return Vec::new();
        }
        self.merged
            .rooms
            .iter()
            .filter_map(|row| {
                let through = row.carry.read_through(row.head_seq)?;
                (through > 0).then(|| (row.room.clone(), through))
            })
            .collect()
    }

    /// Whether something about this Fonso is different since the newest page of its history was asked for: its board, its
    /// open questions, or how much works for it. Not everything that changes the page is told that way.
    pub fn history_is_outdated(&self, fonso: &FonsoId) -> bool {
        self.histories.is_outdated(fonso, &self.merged.fonsos)
    }

    /// To be called just before a part is read. An answer to an earlier reading of the same part isn't taken any more.
    ///
    /// `None` if the computer isn't paired.
    pub fn begin(&mut self, computer: &ComputerKey, part: Part) -> Option<Begun> {
        let index = self.index_of(computer)?;
        self.begun += 1;
        let number = self.begun;
        let mut fonsos = Vec::new();
        if part == Part::Places {
            let all = self.all_fonsos();
            self.said[index].asks_about(&all);
            fonsos.extend(all);
        }
        let (mark, if_revision) = self.said[index].begin(part, number);
        Some(Begun {
            asked: Asked { number, mark },
            if_revision,
            fonsos,
        })
    }

    /// To be called just before the board of a Fonso is read. An answer to an earlier reading doesn't count any more once
    /// this one is answered.
    pub fn begin_board(&mut self, computer: &ComputerKey, fonso: &FonsoId, now: Now) -> BoardAsked {
        self.begun += 1;
        let around = self.around(fonso, now);
        (self.boards).begin(fonso, computer, self.begun, &around)
    }

    /// The paired computer that has this Fonso now, and so its board. `None` when it's somewhere else, or nobody knows.
    pub fn computer_of(&self, fonso: &FonsoId) -> Option<ComputerKey> {
        holder_of(&self.merged.fonsos, fonso)
    }

    /// Those of these rows of the room that is shown that are posts, in the order of `keys`.
    pub fn posts_in<'a>(&'a self, room: &RoomId, keys: &'a [RowKey]) -> Vec<PostNear<'a>> {
        self.open_rooms.posts_in(room, keys)
    }

    /// The post as shown, with the names a whole block can carry out of the room.
    pub fn post_for_copy(
        &self,
        room: &RoomId,
        seq: u64,
    ) -> Option<(&PostRow, HashMap<String, Named>)> {
        self.open_rooms.post_for_copy(room, seq, |fonso| {
            let row = self.merged.fonsos.iter().find(|row| row.fonso == *fonso)?;
            row.name.who.name.clone()
        })
    }

    /// The preview of a local post, with the room's names at the time of the tap.
    pub fn sent_for_copy(
        &self,
        room: &RoomId,
        command: &chat_outbox::MessageId,
    ) -> Option<(&phone_words::Written, HashMap<String, Named>)> {
        self.open_rooms.sent_for_copy(room, command, |fonso| {
            let row = self.merged.fonsos.iter().find(|row| row.fonso == *fonso)?;
            row.name.who.name.clone()
        })
    }

    /// The paired computer whose machine has this id. `None` when none has it, and also when two claim it, because then nobody knows which
    /// one is meant.
    pub fn computer_with_machine(&self, id: &str) -> Option<ComputerKey> {
        let paired = self.said.iter().map(|said| &said.paired);
        let mut its = paired.filter(|its| place_id(its) == Some(id));
        match (its.next(), its.next()) {
            (Some(only), None) => Some(only.key.clone()),
            _ => None,
        }
    }

    /// Whether the computer whose machine has this id is paired. `None` when nobody can say it, because a paired one has never said its id.
    pub fn is_machine_paired(&self, id: &str) -> Option<bool> {
        let ids = || self.said.iter().map(|said| place_id(&said.paired));
        if ids().any(|its| its == Some(id)) {
            return Some(true);
        }
        ids().all(|its| its.is_some()).then_some(false)
    }

    /// The Fonsos in the room that is open, as its computer has named them.
    pub fn fonsos_in(&self, room: &RoomId) -> impl Iterator<Item = &FonsoId> {
        self.open_rooms.fonsos_in(room)
    }

    /// Whom these words would call in an open room, and what kind of room it is. A room that isn't open calls nobody.
    pub fn addresses_in(&self, room: &RoomId, text: &str) -> (Addresses, RoomKind) {
        let name = |fonso: &FonsoId| {
            let row = (self.merged.fonsos.iter()).find(|row| row.fonso == *fonso)?;
            row.name.who.name.clone()
        };
        let (addresses, kind) = self.open_rooms.addresses(room, text, name);
        let listed = || self.rooms.listed(room).map(|listed| listed.kind);
        let kind = Some(kind).filter(|kind| *kind != RoomKind::Unknown);
        (addresses, kind.or_else(listed).unwrap_or_default())
    }

    /// Everybody whose face is on a page now.
    pub fn portraits(&self) -> &Portraits {
        &self.portraits
    }

    /// The latest failure to record when the person is looking at this chat.
    pub fn unseen_failure(&self, fonso: &FonsoId) -> Option<Millis> {
        let row = self.merged.fonsos.iter().find(|row| row.fonso == *fonso)?;
        let at = row.run.as_ref()?.carry.last_failed?;
        self.seen_failures
            .get(fonso)
            .is_none_or(|seen| at > *seen)
            .then_some(at)
    }

    /// The same for one Fonso, wherever it is. `None` if no computer names it.
    pub fn portrayed(&self, fonso: &FonsoId, real: Millis) -> Option<Portrayed> {
        let row = (self.merged.fonsos.iter()).find(|row| row.fonso == *fonso)?;
        Some(portrayed(
            row,
            &computers_of(&self.said, &self.known, &self.quiet),
            real,
            self.seen_failures.get(fonso).copied(),
        ))
    }

    /// The face that a Fonso was given for these rows.
    pub fn face(&self, fonso: &FonsoId, rows: FaceIn) -> Face {
        self.faces.of(fonso, rows)
    }

    /// Rises each time the [`portraits`](Self::portraits) are others than before: when a Fonso comes or goes, looks
    /// different or has another picture, and when the dock is in another order.
    pub fn portraits_revision(&self) -> u64 {
        self.portraits_revision
    }

    /// The dock from left to right.
    pub(crate) fn dock_order(&self) -> &[FonsoId] {
        self.dock.order()
    }

    /// The Fonso that is chosen in the dock. The page can already be that of another one, which has just come into the middle.
    pub fn chosen(&self) -> Option<&FonsoId> {
        self.dock.chosen()
    }

    /// The Fonsos beside this one in the dock.
    pub fn beside(&self, fonso: &FonsoId) -> Vec<FonsoId> {
        let order = self.dock.order();
        let Some(place) = order.iter().position(|its| its == fonso) else {
            return Vec::new();
        };
        let left = place.checked_sub(1).and_then(|place| order.get(place));
        left.into_iter()
            .chain(order.get(place + 1))
            .cloned()
            .collect()
    }

    /// Whether the board of a Fonso is another one than the phone has, by the word of its row of the fleet. A board that
    /// the phone doesn't have counts, too, if the row says that there is one.
    pub fn board_has_changed(&self, fonso: &FonsoId) -> bool {
        (self.boards).has_changed(fonso, board_changed_at(&self.merged.fonsos, fonso))
    }

    /// Whether a board has to be read although its watch says nothing: the watch stands, and what it said last wasn't
    /// taken, because the Fonso was on another computer for a moment. To be asked when a watch that stands already is
    /// needed again.
    pub fn board_must_be_read(&self, fonso: &FonsoId) -> bool {
        self.boards.must_be_read(fonso)
    }

    /// Where to open the watch of a part, sent to the service as it is. To be called just before that, because a list of
    /// which only some parts have come is given up here. `None` if the watch has to begin from nothing.
    ///
    /// For the names it's their token, also for those from the disk, because a watch of the names only says that they are
    /// different now. The rows of the fleet have to be brought up to date by the watch itself, and the list from the disk
    /// is no beginning for that. For the places there is never a cursor.
    pub fn cursor(&mut self, computer: &ComputerKey, part: Part) -> Option<Json> {
        let index = self.index_of(computer)?;
        self.said[index].cursor(part)
    }

    /// Where every Fonso, question and room is now, as far as a paired computer has it.
    ///
    /// It copies the whole list, so it's not for every day. It's for the unpairing of a computer: words that the person has
    /// written stay when what they are for is on another one.
    pub fn whereabouts(&self) -> Whereabouts {
        let fonsos = self.merged.fonsos.iter().filter_map(|row| {
            let Location::On(computer) = &row.location else {
                return None;
            };
            Some((row.fonso.clone(), computer.clone()))
        });
        let questions = self.merged.questions.iter();
        let rooms = self.merged.rooms.iter();
        Whereabouts {
            fonsos: fonsos.collect(),
            questions: questions
                .map(|row| (row.question.clone(), row.computer.clone()))
                .collect(),
            rooms: rooms
                .map(|row| (row.room.clone(), row.computer.clone()))
                .collect(),
        }
    }

    /// The same as if this computer were gone already. Several can have the same room, and then another one serves it.
    pub fn whereabouts_without(&self, computer: &ComputerKey) -> Whereabouts {
        let mut whereabouts = self.whereabouts();
        for (room, on) in &mut whereabouts.rooms {
            if on == computer {
                let mut others = self.said.iter().filter(|said| said.paired.key != *computer);
                if let Some(other) = others.find(|said| said.has_room(room)) {
                    *on = other.paired.key.clone();
                }
            }
        }
        whereabouts
    }

    /// How many times the content of a row was compared so far. Only for the test that counts it.
    #[doc(hidden)]
    pub fn compared(&self) -> u64 {
        let page = self.fonso.as_ref().map_or(0, FonsoPage::compared);
        let details = self.details.as_ref().map_or(0, DetailsPage::compared);
        let rooms = self.rooms.compared() + self.open_rooms.compared();
        self.home.compared() + self.bell.compared() + page + details + rooms
    }

    /// How many boards were read from their bytes for a page so far. For the same tests.
    #[doc(hidden)]
    pub fn boards_read(&self) -> u64 {
        self.boards.read()
    }

    fn around(&self, fonso: &FonsoId, now: Now) -> Around {
        Around {
            holder: self.computer_of(fonso),
            row: board_changed_at(&self.merged.fonsos, fonso),
            last: self.begun,
            now,
        }
    }

    /// The phone knows something else now that the lanes depend on.
    fn lanes_are_stale(&mut self) {
        if let Some(page) = &mut self.fonso {
            page.is_stale = true;
        }
    }

    /// While the names of one computer weren't read, a Fonso that nobody names isn't gone.
    pub(crate) fn all_names_are_read(&self) -> bool {
        let mut computers = self.known.computers.iter();
        computers.all(|computer| computer.directory.is_some())
    }

    /// The lanes that name another Fonso may read differently now, and boards of Fonsos that are gone have to go.
    fn names_are_others(&mut self) {
        self.lanes_are_stale();
        if self.all_names_are_read() {
            let known = self.merged.fonsos.iter().map(|row| &row.fonso).collect();
            self.boards.keep_only(&known);
        }
    }

    fn index_of(&self, computer: &ComputerKey) -> Option<usize> {
        self.said
            .iter()
            .position(|said| said.paired.key == *computer)
    }

    /// Every Fonso that any computer lists by name.
    fn all_fonsos(&self) -> BTreeSet<FonsoId> {
        let directories = (self.known.computers.iter()).filter_map(|its| its.directory.as_ref());
        directories
            .flat_map(|directory| directory.rows.iter().map(|row| row.fonso.clone()))
            .collect()
    }

    fn take_in(&mut self, input: Input, now: Now, output: &mut Output) -> Effect {
        let mut effect = Effect::default();
        match input {
            Input::Computers(paired) => {
                // What was chosen goes with the pairing, so a computer that is paired later begins as every other one.
                (self.quiet).retain(|key| paired.iter().any(|one| one.key == *key));
                self.pair(paired, &mut output.store);
                effect.merge = true;
                effect.names = true;
            }
            Input::Restored {
                computer,
                part,
                body,
                last_answer,
            } => {
                let Some(index) = self.index_of(&computer) else {
                    return effect;
                };
                let said = &mut self.said[index];
                let notices = said.unread_notices();
                effect.merge = said.restore(part, &body, &mut self.known.computers[index]);
                effect.pages = said.unread_notices() != notices;
                self.rooms.is_stale |= part == Part::Rooms;
                if let Reach::Connecting { last_answer: known } = said.reach {
                    let last_answer = known.max(Some(last_answer));
                    effect.merge |= self.set_reach(index, Reach::Connecting { last_answer });
                }
                if part == Part::Names && effect.merge {
                    directories(&self.said, &mut self.known.computers);
                    effect.names = true;
                }
            }
            Input::RestoredBoard(kept) => {
                let is_named = self.merged.fonsos.iter().any(|row| row.fonso == kept.fonso);
                if self.index_of(&kept.computer).is_none() {
                    // It goes with everything else of a computer that isn't paired.
                } else if !is_named && self.all_names_are_read() {
                    self.boards.drop_kept(kept.fonso);
                } else {
                    if let Some(page) = self.fonso.as_mut().filter(|it| it.fonso == kept.fonso) {
                        page.is_stale = true;
                        effect.fonso = true;
                    }
                    let holder = self.computer_of(&kept.fonso);
                    self.boards.restore(kept, holder);
                }
            }
            Input::RestoredRoom(kept) => {
                if self.index_of(&kept.computer).is_some() {
                    self.open_rooms.restore(kept);
                }
            }
            Input::ShownRoom(room) => self.open_rooms.show(room, now),
            Input::OnRoom(what) => {
                if let Some(room) = self.open_rooms.shown().cloned()
                    && let Some(read) = self.open_rooms.on(&room, what)
                {
                    let row = self.merged.rooms.iter().find(|row| row.room == room);
                    let mark = self.rooms.seen(read, row);
                    let on = self.open_rooms.computer_of(&room).cloned();
                    output.read.extend(on.zip(mark));
                }
            }
            Input::Room {
                room,
                ticket,
                hears,
            } => {
                let count = self.head_of(&room).map_or(0, |(_, said)| said);
                let (said, shows) = self.open_rooms.hears(&room, ticket, hears, count, now);
                output.room = Some(said);
                output.room_shows = shows;
            }
            Input::LookAtRoom { room, mark } => self.open_rooms.look_again(&room, mark),
            Input::Posts(posts) => output.room_shows = self.open_rooms.set_posts(posts),
            Input::OutboxWords(words) => self.open_rooms.use_outbox_words(words),
            Input::Agrees {
                room,
                seq,
                is_under_way,
            } => self.open_rooms.agrees(room, seq, is_under_way),
            Input::Answers { room, seq } => self.open_rooms.answers(room, seq),
            Input::ReadIsTold(answer) => self.rooms.is_told(&answer),
            Input::ReadIsRefused(room) => self.rooms.is_refused(&room),
            Input::NoticesRead(computer, how) => {
                if let Some(index) = self.index_of(&computer) {
                    let said = &mut self.said[index];
                    let before = said.unread_notices();
                    said.notices_were_read(how, self.begun);
                    effect.pages = said.unread_notices() != before;
                }
            }
            Input::Shown(fonso) => {
                let page = self.fonso.as_mut();
                if let Some(page) = page.filter(|page| Some(&page.fonso) == fonso.as_ref()) {
                    if std::mem::take(&mut page.passes) {
                        let holder = holder_of(&self.merged.fonsos, &page.fonso);
                        self.boards.show(&page.fonso, holder, true);
                        effect.fonso = true;
                    }
                } else {
                    if let Some(fonso) = &fonso {
                        self.boards.show(fonso, self.computer_of(fonso), true);
                    }
                    self.fonso = fonso.map(|fonso| FonsoPage::new(fonso, false));
                    effect.fonso = true;
                }
            }
            Input::Dock(DockCommand::Passes(fonso)) => {
                if (self.fonso.as_ref()).is_none_or(|page| page.fonso != fonso) {
                    self.boards.show(&fonso, self.computer_of(&fonso), false);
                    self.fonso = Some(FonsoPage::new(fonso, true));
                    effect.fonso = true;
                }
            }
            Input::ShownFilter(is_shown) => {
                if is_shown != self.filter_page.is_some() {
                    self.filter_page = is_shown.then(|| Page::new(FilterFacts::default()));
                    effect.pages = is_shown;
                }
            }
            Input::Board {
                computer,
                fonso,
                news,
            } => {
                if self.index_of(&computer).is_none() {
                    return effect;
                }
                let around = self.around(&fonso, now);
                let (said, is_another) = self.boards.take(&computer, &fonso, news, &around);
                output.board = said;
                if let Some(page) = self.fonso.as_mut().filter(|page| page.fonso == fonso) {
                    page.is_stale |= is_another;
                    effect.fonso = true;
                }
            }
            Input::BoardsOver {
                computer,
                lived_until,
            } => {
                self.boards.session_is_over(&computer, lived_until);
                self.histories.session_is_over(&computer);
                effect.fonso = true;
            }
            Input::ShownDetails(fonso) => {
                let shown = self.details.as_ref().map(|page| &page.fonso);
                if shown != fonso.as_ref() {
                    if let Some(fonso) = &fonso {
                        let holder = self.computer_of(fonso);
                        self.histories.show(fonso, holder.as_ref());
                    }
                    self.details = fonso.map(DetailsPage::new);
                    effect.details = true;
                }
            }
            Input::OnDetails(what) => {
                if let Some(page) = &mut self.details {
                    let ask = page.on(what, &mut self.histories, now);
                    output.asks.extend(ask);
                    effect.details = true;
                }
            }
            Input::History {
                computer,
                asked,
                news,
            } => {
                let shown = self.details.as_ref().map(|page| &page.fonso);
                let (said, beside) = self.histories.hears(&computer, asked, news, shown, now);
                effect.fonso = matches!(said, crate::HistorySaid::Taken);
                output.history = Some(said);
                output.asks.extend(beside);
                if let Some(page) = &mut self.details {
                    page.is_stale = true;
                    effect.details = true;
                    output
                        .asks
                        .extend(page.opens_the_awaited(&mut self.histories, now));
                }
            }
            Input::Answer {
                computer,
                part,
                asked,
                bodies,
            } => self.answer(&computer, part, asked, &bodies, now, output, &mut effect),
            Input::Failed {
                computer,
                part,
                asked,
            } => {
                if let Some(index) = self.index_of(&computer) {
                    self.said[index].fail(part, asked, self.begun);
                }
            }
            Input::Notice {
                computer,
                part,
                body,
            } => {
                let Some(index) = self.index_of(&computer) else {
                    return effect;
                };
                let told = Told {
                    merge: &mut self.known.computers[index],
                    real: now.real,
                    last: self.begun,
                };
                let before = (
                    self.said[index].fleet_is_new(),
                    self.said[index].unread_notices(),
                );
                let mut garbled = None;
                effect.merge = self.said[index].notice(part, &body, told, &mut garbled);
                output.unreadable.extend(garbled.map(|why| Unread {
                    computer,
                    part,
                    kind: UnreadKind::Notice,
                    reason: why.0,
                }));
                let said = &self.said[index];
                effect.pages = (said.fleet_is_new(), said.unread_notices()) != before;
                self.rooms_have_said(index, part);
                self.heard(index, now, &mut effect);
            }
            Input::Reach { computer, reach } => {
                if let Some(index) = self.index_of(&computer) {
                    effect.merge = self.set_reach(index, reach);
                }
            }
            Input::Offline(offline) => {
                effect.pages = self.offline != offline;
                self.offline = offline;
            }
            Input::Faces(new) => {
                effect.pages = self.faces.take(new);
                if effect.pages {
                    self.open_rooms.is_stale(false);
                }
            }
            Input::Unsent(unsent) => {
                effect.pages = self.unsent != unsent;
                self.unsent = unsent;
            }
            Input::Dock(DockCommand::Touched(on)) => effect.dock = Some(DockEvent::Touched(on)),
            Input::Dock(DockCommand::Chosen(fonso)) => {
                effect.dock = Some(DockEvent::Chosen(fonso));
            }
            Input::Dock(DockCommand::Filter { value, is_chosen }) => {
                if self.filter.switch(value, is_chosen) {
                    effect.dock = Some(DockEvent::Filter);
                    effect.pages = true;
                }
            }
            Input::Dock(DockCommand::ClearFilter) => {
                if self.filter.clear() {
                    effect.dock = Some(DockEvent::Filter);
                    effect.pages = true;
                }
            }
            Input::BellOrder(order) => {
                effect.pages = self.bell_order != order;
                self.bell_order = order;
            }
            Input::Alerts { computer, on } => {
                effect.pages = match on {
                    true => self.quiet.remove(&computer),
                    false => self.index_of(&computer).is_some() && self.quiet.insert(computer),
                };
            }
            Input::AtFeatures(waits) => {
                effect.pages = self.at_features != waits;
                self.at_features = waits;
            }
            Input::ReviewSeen(seen) => {
                effect.pages = match (&self.review_seen, &seen) {
                    (Some(old), Some(new)) => !Arc::ptr_eq(old, new),
                    (old, new) => old.is_some() != new.is_some(),
                };
                self.review_seen = seen;
            }
            Input::Account(account) => {
                effect.pages = self.account != account;
                self.account = account;
            }
            Input::Settled(settled) => {
                effect.merge = self.settled != settled;
                self.settled = settled;
            }
            Input::Front { away } => {
                for said in &mut self.said {
                    said.heard_since = false;
                }
                effect.dock = Some(DockEvent::Front { away });
            }
            Input::SeenFailures(failures) => {
                for (fonso, at) in failures {
                    let seen = self.seen_failures.entry(fonso).or_insert(Millis::MIN);
                    if at > *seen {
                        *seen = at;
                        effect.pages = true;
                    }
                }
            }
            Input::Language(language) => {
                effect.pages = self.language != language;
                self.language = language;
            }
            Input::Leaving | Input::Tick => {}
        }
        effect
    }

    #[allow(clippy::too_many_arguments)]
    fn answer(
        &mut self,
        computer: &ComputerKey,
        part: Part,
        asked: Asked,
        bodies: &[Vec<u8>],
        now: Now,
        output: &mut Output,
        effect: &mut Effect,
    ) {
        let Some(index) = self.index_of(computer) else {
            return;
        };
        let said = &mut self.said[index];
        if !said.slot(part).awaits(asked.number) {
            return;
        }
        let told = Told {
            merge: &mut self.known.computers[index],
            real: now.real,
            last: self.begun,
        };
        let before = (said.fleet_is_new(), said.unread_notices());
        let mut next = None;
        let changed = match said.answer(part, asked.mark, bodies, told, &mut next) {
            Ok(changed) => changed,
            Err(why) => {
                said.fail(part, asked, self.begun);
                effect.pages |= said.was_readable(part, false);
                output.unreadable.push(Unread {
                    computer: computer.clone(),
                    part,
                    kind: UnreadKind::Answer,
                    reason: why.0,
                });
                return;
            }
        };
        effect.merge |= changed;
        // With more pages to come, it isn't known yet whether the whole answer can be read.
        if next.is_none() {
            effect.pages |= said.was_readable(part, true);
        }
        // The same rows as those from the disk are news all the same: only now may the page say what a Fonso does. And the number of the
        // notices can be another one beside rows that are the same.
        effect.pages |= (said.fleet_is_new(), said.unread_notices()) != before;
        self.rooms_have_said(index, part);
        if let Some(next) = next {
            output.next_page.push((computer.clone(), part, asked, next));
        }
        if part == Part::Names && changed {
            directories(&self.said, &mut self.known.computers);
            self.ask_about_new_fonsos();
            effect.names = true;
            output.new_names = Some(computer.clone());
        }
        self.heard(index, now, effect);
    }

    /// The list of rooms of this computer may be another one.
    fn rooms_have_said(&mut self, index: usize, part: Part) {
        if part == Part::Rooms {
            self.said[index].rooms_said += 1;
            self.rooms.is_stale = true;
        }
    }

    /// A Fonso that is new in the names has no place yet, and the next reading of the places can be far away.
    fn ask_about_new_fonsos(&mut self) {
        let all = self.all_fonsos();
        for said in &mut self.said {
            if !said.was_asked_about(&all) {
                said.slot(Part::Places).need(self.begun);
            }
        }
    }

    /// Notes that a computer has said something.
    fn heard(&mut self, index: usize, now: Now, effect: &mut Effect) {
        let said = &mut self.said[index];
        said.heard_at = Some(now.real);
        said.heard_since = true;
        // The dock waits for the needs of all computers before it sorts, so an answer that is only the first of several
        // isn't enough.
        let all = self.said.iter().all(Said::is_complete);
        effect.dock = Some(DockEvent::Answered { all });
    }

    fn set_reach(&mut self, index: usize, reach: Reach) -> bool {
        let changed = self.said[index].reach != reach;
        self.said[index].reach = reach;
        self.known.computers[index].silent_since = computers::silent_since(reach);
        if changed {
            self.rooms.is_stale = true;
            self.open_rooms.is_stale(true);
        }
        changed
    }

    /// Whether the person has switched the alerts of this computer off, see [`Input::Alerts`].
    pub fn is_quiet(&self, computer: &ComputerKey) -> bool {
        self.quiet.contains(computer)
    }

    /// Takes over the list of paired computers. What is known of those that stay is kept.
    fn pair(&mut self, paired: Vec<PairedComputer>, store: &mut Vec<StoreAction>) {
        let old = mem::take(&mut self.said)
            .into_iter()
            .zip(mem::take(&mut self.known.computers));
        let mut old: HashMap<ComputerKey, (Said, Computer<Facts>)> = old
            .map(|(said, merge)| (said.paired.key.clone(), (said, merge)))
            .collect();
        let mut listed = HashSet::new();
        for paired in paired {
            if !listed.insert(paired.key.clone()) {
                continue;
            }
            let (mut said, mut merge) = old.remove(&paired.key).unwrap_or_else(|| {
                let said = Said::new(paired.clone());
                let mut merge = Computer::new(paired.key.clone());
                merge.silent_since = computers::silent_since(said.reach);
                (said, merge)
            });
            merge.box_id = paired.box_id.clone();
            said.paired = paired;
            self.said.push(said);
            self.known.computers.push(merge);
        }
        let mut gone: Vec<ComputerKey> = old.into_keys().collect();
        gone.sort();
        for computer in &gone {
            self.boards.forget_computer(computer);
            self.histories.forget_computer(computer);
            self.open_rooms.forget_computer(computer);
            self.rooms.forget_computer(computer);
        }
        self.rooms.is_stale = true;
        self.open_rooms.is_stale(true);
        if let Some(page) = &mut self.details {
            page.is_stale = true;
        }
        store.extend(gone.into_iter().map(StoreAction::Forget));
        directories(&self.said, &mut self.known.computers);
        self.ask_about_new_fonsos();
    }

    /// The Fonsos for the dock.
    ///
    /// Computers that don't share their names each know only their own Fonsos. While the names of one weren't read, a
    /// Fonso that nobody has named isn't gone. It keeps its place in the dock and stays the chosen one, or a start would
    /// lose the order of all computers but the first.
    ///
    /// The filter has decided which of them. While something about one isn't read that it goes by, one that stands in the dock stays.
    fn dock_view(&self) -> DockView {
        let standing: HashSet<&FonsoId> = self.dock.order().iter().collect();
        let mut view = self.merged.dock_view(|row| {
            let is_known = self.is_known_for_the_filter(&row.location);
            self.filter.lets_through(&row.fonso, is_known, &standing)
        });
        if (self.known.computers.iter()).all(|computer| computer.directory.is_some()) {
            return view;
        }
        let named: HashSet<&FonsoId> = self.merged.fonsos.iter().map(|row| &row.fonso).collect();
        let waited_for: BTreeSet<&FonsoId> = (self.dock.order().iter())
            .chain(self.dock.chosen())
            .filter(|fonso| !named.contains(fonso))
            .collect();
        view.needs.extend(waited_for.into_iter().map(|fonso| Need {
            fonso: fonso.clone(),
            stopping: 0,
            others: 0,
            blocked: false,
            working: false,
            latest_activity: None,
        }));
        view
    }

    /// The rows of the computers may be others, and the filter goes by them.
    fn filter_follows(&mut self) {
        let computers: Vec<ComputerKey> = self
            .said
            .iter()
            .map(|said| said.paired.key.clone())
            .collect();
        self.filter.follow(&self.merged.fonsos, &computers);
        let mut known = self.known.computers.iter();
        let is_all_read = !computers.is_empty()
            && known.all(|its| {
                its.directory.is_some() && its.places.is_some() && its.running.is_some()
            });
        if is_all_read {
            (self.filter).drop_what_is_gone(&self.merged.fonsos, &computers);
        }
    }

    /// Whether everything has been read that a filter can ask about a Fonso at this place.
    fn is_known_for_the_filter(&self, location: &Location) -> bool {
        let mut computers = self.known.computers.iter();
        match location {
            Location::On(on) => {
                computers.any(|computer| computer.key == *on && computer.running.is_some())
            }
            Location::Unknown => computers.all(|computer| computer.places.is_some()),
            Location::NotRunning | Location::Archived | Location::Elsewhere { .. } => true,
        }
    }

    /// The person wants to see this Fonso, whatever the filter says.
    fn invite(&mut self, fonso: &FonsoId) {
        let row = (self.merged.fonsos.iter()).find(|row| row.fonso == *fonso);
        let can_stand_there = match row {
            Some(row) => row.location != Location::Archived,
            None => self.dock.order().is_empty() || self.dock.order().contains(fonso),
        };
        if can_stand_there {
            let is_hidden = !self.filter.has_room_for(fonso);
            self.filter.guest = is_hidden.then(|| fonso.clone());
        }
    }

    /// One that the filter hides stays only as long as it's chosen. As soon as it fits by itself, it's one like all others.
    fn look_after_the_guest(&mut self) {
        let Some(guest) = &self.filter.guest else {
            return;
        };
        let row = (self.merged.fonsos.iter()).find(|row| row.fonso == *guest);
        let is_known = row.is_some_and(|row| self.is_known_for_the_filter(&row.location));
        if self.filter.chosen().is_empty()
            || self.dock.chosen() != Some(guest)
            || (is_known && self.filter.has_room_for(guest))
        {
            self.filter.guest = None;
        }
    }

    fn merge(&mut self) {
        let (mut merged, memory) = merge(&self.known, &self.memory);
        self.settled.take_out(&mut merged, &self.known);
        self.rooms.is_stale |= self.merged.rooms != merged.rooms;
        self.merged = merged;
        if self.memory != memory {
            self.memory = memory;
            let saved = self.memory.saved();
            if saved != self.on_disk.memory {
                self.on_disk.memory = saved;
                self.on_disk.memory_pace.touch();
            }
        }
    }

    fn make_pages(&mut self, real: Millis) {
        let computers = computers_of(&self.said, &self.known, &self.quiet);
        let fonsos: HashMap<&FonsoId, usize> = (self.merged.fonsos.iter().enumerate())
            .map(|(index, row)| (&row.fonso, index))
            .collect();
        let find = |fonso: &FonsoId| fonsos.get(fonso).copied();

        let rows = self
            .dock
            .order()
            .iter()
            .filter_map(|id| find(id).and_then(|index| self.merged.fonsos.get(index)))
            .map(|row| {
                home::home_row(
                    row,
                    &computers,
                    &self.faces,
                    &self.unsent,
                    &self.seen_failures,
                    (real, self.language),
                    None,
                )
            })
            .collect();
        let facts = HomeFacts {
            chosen: (self.dock.chosen())
                .filter(|chosen| find(chosen).is_some())
                .cloned(),
            names_read: self.merged.names_read,
            paired: !self.said.is_empty(),
            offline: self.offline,
            filter: (self.filter).is(&self.merged.fonsos, self.dock.order().is_empty()),
            rooms_name_you: self.rooms.has_dot(),
        };
        self.home.set(rows, facts);

        if let Some(page) = &mut self.filter_page {
            let (rows, facts) = self.filter.page(&self.merged.fonsos, &computers);
            page.set(rows, facts);
        }

        let rows = bell::rows(
            &self.at_features,
            &self.merged,
            find,
            &computers,
            &self.faces,
            (self.bell_order, self.language, self.review_seen.as_deref()),
            real,
        );
        let facts = bell::beside(
            &self.at_features,
            &self.merged,
            &computers,
            self.account,
            self.bell_order,
            self.offline,
        );
        let mut glances = BTreeMap::<_, Vec<_>>::new();
        for row in &rows {
            if let NeedsKey::Approval(key) = &row.key
                && let Some(words) = &row.approval_words
                && row.readable
                && (words.card.is_some()
                    || matches!(&row.words, facts::Words::Approval { line, .. }
                        if !matches!(line.as_ref(), phone_approval::GlanceLine::Question(_) | phone_approval::GlanceLine::Unreadable)))
            {
                glances
                    .entry(key.computer.clone())
                    .or_default()
                    .push((key.id.as_str().to_owned(), words.clone()));
            }
        }
        self.approval_glances
            .retain(|key, _| glances.contains_key(key));
        for (computer, mut rows) in glances {
            rows.sort_unstable_by(|one, other| one.0.cmp(&other.0));
            let kept = self.approval_glances.entry(computer).or_default();
            if kept.as_ref() != rows.as_slice() {
                *kept = rows.into();
            }
        }
        self.bell.set(rows, facts);

        let sleepy = self.merged.fonsos.iter().filter_map(home::gets_sleepy_at);
        let ends = (self.merged.approvals.iter()).filter_map(|row| row.carry.ends_at);
        self.pauses.clear();
        let mut pause_wake = None;
        for row in &self.merged.fonsos {
            if let Some(pause) = home::shown_pause(row, &computers) {
                self.pauses.insert(
                    row.fonso.clone(),
                    home::PauseWords::at(pause, real, self.language),
                );
                pause_wake = pause_wake
                    .into_iter()
                    .chain(pause.next_wake(real, Zone::Local))
                    .min();
            }
        }
        self.clock = Clock::around(real, sleepy.chain(ends).chain(pause_wake));
        if !self.pauses.is_empty() {
            self.clock.from = real;
        }

        let portrayed = |fonso: &FonsoId| {
            let row = self.merged.fonsos.get(find(fonso)?)?;
            Some(portrayed(
                row,
                &computers,
                real,
                self.seen_failures.get(fonso).copied(),
            ))
        };
        let dock: Vec<Portrayed> = (self.home.rows().iter())
            .filter_map(|row| portrayed(&row.fonso))
            .collect();
        let mut waiting = HashSet::new();
        let bell = self.bell.rows().iter().filter_map(|row| {
            let fonso = &row.fonso.as_ref()?.fonso;
            waiting.insert(fonso).then(|| portrayed(fonso)).flatten()
        });
        let portraits = Portraits {
            page: self.portraits.page.clone(),
            bell: bell.collect(),
            chosen: (self.dock.chosen())
                .and_then(|chosen| dock.iter().position(|its| its.fonso == *chosen)),
            dock,
        };
        if self.portraits != portraits {
            self.portraits = portraits;
            self.portraits_revision += 1;
        }
    }

    /// The fleet's pause words for a Fonso listed on another page, if no higher-priority state applies.
    pub fn pause_words(&self, fonso: &FonsoId) -> Option<&home::PauseWords> {
        self.pauses.get(fonso)
    }

    /// After [`make_pages`](Self::make_pages), if both have to be made, because it shows some of the bell's rows.
    fn make_fonso_page(&mut self, now: Now) {
        if let Some(page) = &mut self.fonso {
            let computers = computers_of(&self.said, &self.known, &self.quiet);
            let phone = Phone {
                fonsos: &self.merged.fonsos,
                bell: self.bell.rows(),
                parked: &self.parked,
                computers,
                faces: &self.faces,
                unsent: &self.unsent,
                seen_failures: &self.seen_failures,
            };
            let detail_pause = self.histories.turn_paused(&page.fonso);
            page.make(&phone, &mut self.boards, now, self.language, detail_pause);
        }
    }

    /// The same for the page of a history.
    fn make_details_page(&mut self, now: Now) {
        if let Some(page) = &mut self.details {
            let phone = Phone {
                fonsos: &self.merged.fonsos,
                bell: self.bell.rows(),
                parked: &self.parked,
                computers: computers_of(&self.said, &self.known, &self.quiet),
                faces: &self.faces,
                unsent: &self.unsent,
                seen_failures: &self.seen_failures,
            };
            page.make(&phone, &mut self.histories, self.language, now);
        }
    }

    /// Both pages of a Fonso have its picture on top.
    ///
    /// One that only goes by doesn't count: its picture stands in the dock already, and nobody is asked for another one.
    fn look_who_is_shown(&mut self, real: Millis) {
        if self.fonso.as_ref().is_some_and(|page| page.passes) {
            return;
        }
        let shown = (self.fonso.as_ref().map(|page| &page.fonso))
            .or(self.details.as_ref().map(|page| &page.fonso));
        let shown = shown.and_then(|fonso| self.portrayed(fonso, real));
        if self.portraits.page != shown {
            self.portraits.page = shown;
            self.portraits_revision += 1;
        }
    }

    /// Hands out what has to be written now. `leaving` leaves nothing behind.
    fn write(&mut self, now: Now, leaving: bool, store: &mut Vec<StoreAction>) {
        for said in &mut self.said {
            let mut tell_moment = leaving;
            for part in Part::ALL {
                if !said.paces[part as usize].write(now.steady, leaving) {
                    continue;
                }
                if let Some(body) = said.body(part) {
                    let computer = said.paired.key.clone();
                    store.push(StoreAction::Part {
                        computer,
                        part,
                        body,
                    });
                    tell_moment = true;
                }
            }
            if tell_moment && let Some(at) = said.heard_at.take() {
                let computer = said.paired.key.clone();
                store.push(StoreAction::LastAnswer { computer, at });
            }
        }
        self.boards.write(now, leaving, store);
        self.open_rooms.write(now, leaving, store);
        let disk = &mut self.on_disk;
        if disk.memory_pace.write(now.steady, leaving) {
            store.push(StoreAction::Memory(disk.memory.clone()));
        }
        let is_same = |(order, chosen): &(Vec<FonsoId>, Option<FonsoId>)| {
            order == self.dock.order() && chosen.as_ref() == self.dock.to_remember()
        };
        if !is_same(&disk.dock) {
            disk.dock = (self.dock.order().to_vec(), self.dock.to_remember().cloned());
            disk.dock_pace.touch();
        }
        if disk.dock_pace.write(now.steady, leaving) {
            let (order, chosen) = disk.dock.clone();
            store.push(StoreAction::Dock { order, chosen });
        }
        // Nobody taps there often enough to wear out the storage.
        if disk.filter != *self.filter.chosen() {
            disk.filter.clone_from(self.filter.chosen());
            store.push(StoreAction::DockFilter(disk.filter.clone()));
        }
        if disk.bell_order != self.bell_order {
            disk.bell_order = self.bell_order;
            disk.bell_pace.touch();
        }
        if disk.bell_pace.write(now.steady, leaving) {
            store.push(StoreAction::BellOrder(disk.bell_order));
        }
    }

    /// The next moment at which something has to be done without an input.
    fn wake_at(&self, now: Now) -> Option<Millis> {
        let paces = self.said.iter().flat_map(|said| &said.paces);
        let disk = &self.on_disk;
        let writes = paces
            .chain([&disk.memory_pace, &disk.dock_pace, &disk.bell_pace])
            .filter_map(Pace::due_at);
        // The caller sleeps by the clock that only runs forward, so the time of day is given as a span from now.
        let by_day = (self.clock.until != Millis::MAX).then(|| {
            let span = self.clock.until.saturating_sub(now.real);
            now.steady.saturating_add(span)
        });
        let page = self.fonso.as_ref().and_then(|page| page.due_at(now));
        let details = self.details.as_ref().and_then(DetailsPage::due_at);
        (writes.chain(self.boards.writes_at()))
            .chain(self.dock.wake_at())
            .chain(by_day)
            .chain(page)
            .chain(details)
            .chain(self.open_rooms.wake_at())
            .min()
    }
}

/// What this computer is called by the others.
fn place_id(computer: &PairedComputer) -> Option<&str> {
    computer.box_id.as_ref().map(|its| its.as_str())
}

/// The paired computers as the rows need them.
pub(crate) fn computers_of<'a>(
    said: &'a [Said],
    known: &'a Known<Facts>,
    quiet: &BTreeSet<ComputerKey>,
) -> Computers<'a> {
    let paired: Vec<PairedComputer> = said.iter().map(|said| said.paired.clone()).collect();
    let names = computers::names(&paired);
    let computers = said.iter().zip(&known.computers).zip(names);
    Computers(
        computers
            .map(|((said, merge), name)| OneComputer {
                key: &said.paired.key,
                place_id: place_id(&said.paired),
                name,
                reach: said.reach,
                unreadable: said.unreadable().to_vec(),
                is_quiet: quiet.contains(&said.paired.key),
                needs_are_read: merge.questions.is_some() && merge.approvals.is_some(),
                fleet_is_read: merge.running.is_some(),
                fleet_is_new: said.fleet_is_new(),
                unread_notices: said.unread_notices(),
            })
            .collect(),
    )
}

fn portrayed(
    from: &FonsoRow<Facts>,
    computers: &Computers<'_>,
    real: Millis,
    seen_failure: Option<Millis>,
) -> Portrayed {
    Portrayed {
        fonso: from.fonso.clone(),
        picture: from.name.picture.clone(),
        mood: match home::standing(from, computers, seen_failure, None, |_| {
            home::Standing::Idle { since: None }
        }) {
            home::Standing::Failed { .. } => home::Mood::Neutral,
            _ => home::mood(from, computers, real),
        },
    }
}

fn holder_of(fonsos: &[FonsoRow<Facts>], fonso: &FonsoId) -> Option<ComputerKey> {
    holder(fonsos.iter().find(|row| row.fonso == *fonso)?).cloned()
}

fn holder(row: &FonsoRow<Facts>) -> Option<&ComputerKey> {
    match &row.location {
        Location::On(computer) => Some(computer),
        _ => None,
    }
}

/// When the board of a Fonso has last changed, by its row of the fleet.
fn board_changed_at(fonsos: &[FonsoRow<Facts>], fonso: &FonsoId) -> Option<Millis> {
    let row = fonsos.iter().find(|row| row.fonso == *fonso)?;
    row.run.as_ref()?.carry.board_changed_at
}
