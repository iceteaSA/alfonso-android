//! The page of one Fonso: its row of the home page, what it needs from the person, and the lanes of its board.

use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

use alfonso_chat::{Language, transcript::FonsoPaused};
use phone_board::{Lane, Parked, Running};
use phone_merge::{ComputerKey, FonsoId, FonsoRow, Keyed, Location, Millis, QuestionId};

use crate::{
    bell::NeedsRow,
    boards::{Boards, Stands},
    computers::Computers,
    faces::Faces,
    facts::Facts,
    home::{self, HomeRow},
    input::{Now, Reach},
    page::{ListChange, Page, Row},
};

/// What is new on the page of a Fonso.
#[derive(Clone, Debug, PartialEq)]
pub struct FonsoNews {
    /// What waits for the person at this Fonso, in the order of the bell.
    pub needs: ListChange<NeedsRow>,
    /// The lanes of its board: first those in which something goes on, then those that have time.
    pub lanes: ListChange<LaneRow>,
    /// What stands beside them.
    pub facts: FonsoFacts,
}

/// One lane of the board, whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaneRow {
    /// The lane.
    pub lane: Lane,
    /// For a lane that has time, the earliest moment for which something in it is announced. All of these stand at the end
    /// of the list. `None` for the others.
    pub later: Option<Millis>,
}

impl Keyed for LaneRow {
    type Key = Arc<str>;
    fn key(&self) -> &Arc<str> {
        &self.lane.id
    }
}

impl Row for LaneRow {
    fn for_a_tap(&self) -> Self {
        self.clone()
    }
}

/// What stands beside the rows of the page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FonsoFacts {
    /// The row of the home page. `None` when no computer names this Fonso, or no names were read yet.
    pub row: Option<HomeRow>,
    /// What is known of its board.
    pub board: BoardFacts,
}

/// What the page says of the board beside its lanes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoardFacts {
    /// Whether there is one.
    pub state: BoardState,
    /// The time of day until which [`state`](Self::state) and the lanes were surely so. `None` when they are so now, and
    /// when nobody has read them yet.
    ///
    /// They count as so now only while the computer that has the Fonso answers and a watch there has said that nothing is
    /// different. A moment here can be older than the truth, and is never newer.
    pub as_of: Option<Millis>,
    /// Why nothing newer comes.
    pub trouble: Option<BoardTrouble>,
    /// How many lanes the computer sent that this version of the app can't read.
    pub unreadable_lanes: u32,
    /// The work that runs for the lanes in which something goes on.
    pub running: Vec<Running>,
}

/// Whether a Fonso has a board. A board without lanes says that nothing is going on, and the other two say no such thing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoardState {
    /// This phone has never read it.
    #[default]
    NotReadYet,
    /// Its computer knows no board of this Fonso.
    NoBoard,
    /// There is one. It can be without lanes.
    Board,
}

/// Why a board isn't brought up to date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardTrouble {
    /// For ten seconds or longer each reading has failed. It's tried again.
    Fails,
    /// The same, because this version of the app can't read what comes, or because it's too large. It's tried again.
    CantBeRead,
    /// The Fonso's computer doesn't give boards to this phone, or is too old for it. Nothing is asked until it offers
    /// something else.
    NotOffered,
}

/// What the phone knows at the moment, for one page.
pub(crate) struct Phone<'a> {
    pub fonsos: &'a [FonsoRow<Facts>],
    /// The rows of the bell.
    pub bell: &'a [NeedsRow],
    /// The questions that the person has put off.
    pub parked: &'a BTreeMap<QuestionId, Parked>,
    pub computers: Computers<'a>,
    pub faces: &'a Faces,
    pub unsent: &'a std::collections::HashMap<FonsoId, home::Unsent>,
    pub seen_failures: &'a std::collections::HashMap<FonsoId, Millis>,
}

/// The page that is shown, with what the screen has of it.
pub(crate) struct FonsoPage {
    pub fonso: FonsoId,
    needs: Page<NeedsRow, ()>,
    lanes: Page<LaneRow, FonsoFacts>,
    /// The Fonso has only just come into the middle of the dock, and the thumb may go on.
    pub passes: bool,
    /// The lanes have to be made anew: another board, other names, or a question that was put off or taken back.
    pub is_stale: bool,
    /// What the lanes were made for: the time of day, and when they are others although nothing has happened.
    made: Option<(Millis, Option<Millis>)>,
    /// What came with the lanes.
    unreadable_lanes: u32,
    running: Vec<Running>,
    /// The state of the board that the lanes were made of.
    state: BoardState,
    /// When something about the board is different although nothing happens, on the clock that only runs forward.
    look_again_at: Option<Millis>,
}

impl FonsoPage {
    pub(crate) fn new(fonso: FonsoId, passes: bool) -> Self {
        Self {
            fonso,
            passes,
            needs: Page::new(()),
            lanes: Page::new(FonsoFacts::default()),
            is_stale: true,
            made: None,
            unreadable_lanes: 0,
            running: Vec::new(),
            state: BoardState::NotReadYet,
            look_again_at: None,
        }
    }

    /// Whether time alone has changed the lanes. When the clock was set back, nobody can say.
    fn lanes_are_over(&self, real: Millis) -> bool {
        self.made
            .is_some_and(|(from, until)| real < from || until.is_some_and(|until| real >= until))
    }

    /// Whether something on the page is due although nothing has happened.
    pub(crate) fn is_due(&self, now: Now) -> bool {
        self.lanes_are_over(now.real) || self.look_again_at.is_some_and(|at| at <= now.steady)
    }

    /// When that is the case next, on the clock that only runs forward.
    pub(crate) fn due_at(&self, now: Now) -> Option<Millis> {
        let until = self.made.and_then(|(_, until)| until);
        let by_day = until.map(|until| {
            let span = until.saturating_sub(now.real);
            now.steady.saturating_add(span)
        });
        by_day.into_iter().chain(self.look_again_at).min()
    }

    /// Sets the page as it is now.
    pub(crate) fn make(
        &mut self,
        phone: &Phone<'_>,
        boards: &mut Boards,
        now: Now,
        language: Language,
        detail_pause: Option<(&ComputerKey, FonsoPaused)>,
    ) {
        let is_its_own =
            |need: &&NeedsRow| (need.fonso.as_ref()).is_some_and(|asker| asker.fonso == self.fonso);
        let needs = phone.bell.iter().filter(is_its_own).cloned().collect();
        self.needs.set(needs, ());

        let stands = boards.look(&self.fonso, now);
        self.is_stale |= stands.state != self.state;
        self.state = stands.state;
        if self.is_stale || self.lanes_are_over(now.real) {
            self.is_stale = false;
            let rows = self.make_lanes(phone, boards, now.real);
            self.lanes.set_rows(rows);
        }
        let row = phone.fonsos.iter().find(|row| row.fonso == self.fonso);
        let detail_pause = detail_pause.zip(row).and_then(|((computer, pause), row)| {
            matches!(&row.location, Location::On(on) if on == computer).then_some(pause)
        });
        let row = row.map(|row| {
            home::home_row(
                row,
                &phone.computers,
                phone.faces,
                phone.unsent,
                phone.seen_failures,
                (now.real, language),
                detail_pause,
            )
        });
        self.look_again_at = stands
            .look_again_at
            .into_iter()
            .chain(home::detail_pause_wake(row.as_ref(), detail_pause, now))
            .min();
        let board = self.facts(&stands, row.as_ref());
        self.lanes.set_facts(FonsoFacts { row, board });
    }

    fn make_lanes(&mut self, phone: &Phone<'_>, boards: &Boards, real: Millis) -> Vec<LaneRow> {
        let Some(board) = boards.board(&self.fonso) else {
            self.made = None;
            self.unreadable_lanes = 0;
            self.running.clear();
            return Vec::new();
        };
        let names: HashMap<&FonsoId, &Arc<str>> = (phone.fonsos.iter())
            .filter_map(|row| Some((&row.fonso, row.name.who.name.as_ref()?)))
            .collect();
        let name = |id: &FonsoId| names.get(id).map(|name| Arc::clone(name));
        let page = board.page(real, name, |question| phone.parked.get(question).copied());
        self.made = Some((real, page.changes_at));
        self.unreadable_lanes = page.unreadable_lanes;
        self.running = page.running;
        let now = page
            .lanes
            .into_iter()
            .map(|lane| LaneRow { lane, later: None });
        let later = page.later.into_iter().map(|its| LaneRow {
            lane: its.lane,
            later: Some(its.next),
        });
        now.chain(later).collect()
    }

    fn facts(&self, stands: &Stands, row: Option<&HomeRow>) -> BoardFacts {
        // The watch can be dead without anybody knowing yet, above all after a while in a pocket. The computer counts as
        // answering only when that has been found out.
        let answers = row.is_some_and(|row| row.reach == Some(Reach::Answering));
        BoardFacts {
            state: stands.state,
            as_of: stands.at.filter(|_| !(stands.is_confirmed && answers)),
            trouble: stands.trouble,
            unreadable_lanes: self.unreadable_lanes,
            running: self.running.clone(),
        }
    }

    pub(crate) fn has_news(&self) -> bool {
        self.needs.has_news() || self.lanes.has_news()
    }

    /// Both lists and the facts go together, so they have one revision.
    pub(crate) fn take(&mut self, revision: u64) -> FonsoNews {
        let (needs, ()) = self.needs.take_as(revision);
        let (lanes, facts) = self.lanes.take_as(revision);
        FonsoNews {
            needs,
            lanes,
            facts,
        }
    }

    pub(crate) fn start_over(&mut self) {
        self.needs.start_over();
        self.lanes.start_over();
    }

    pub(crate) fn needs(&self) -> &Page<NeedsRow, ()> {
        &self.needs
    }

    /// See [`Views::compared`](crate::Views::compared).
    pub(crate) fn compared(&self) -> u64 {
        self.needs.compared() + self.lanes.compared()
    }
}
