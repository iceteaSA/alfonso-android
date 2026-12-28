//! The board of the Fonso whose page is shown, and those of its two neighbours in the dock.
//!
//! A board is of one Fonso and on one computer, and both change: the person goes from page to page, and a Fonso moves. So
//! what the keeper is told to keep is worked out here each time one of them is different.
//!
//! | From | To | Rule | In |
//! |---|---|---|---|
//! | the dock while it moves | pages | the page of whoever comes into the middle, and nothing for anybody else | [`pass`](Meeting::pass) |
//! | one who has rested there for a moment | pages, then keeper | it's the chosen one, and its page is shown like one that was tapped | [`comes_to_rest`](Meeting::comes_to_rest) |
//! | the page that is shown | keeper `Wanted` | its board, from the computer that has the Fonso now | [`wanted_boards`](Meeting::wanted_boards) |
//! | pages: the Fonso is on another computer | keeper `Wanted` | the same once more | [`follow_the_fonso`](Meeting::follow_the_fonso) |
//! | a page that has been shown for a while | keeper `Wanted` | the neighbours' boards that have changed, once | [`look_beside`](Meeting::look_beside) |
//! | driver: a notice of a board | pages, then keeper | `NothingNew` when the pages hold what it names | [`board_noticed`](Meeting::board_noticed) |
//! | driver: an answer | pages, then keeper | `Failed` when the pages couldn't read it | [`board_answered`](Meeting::board_answered) |
//! | driver or keeper: the end of a watch | pages | with the moment until which it surely stood | [`board_watch_is_over`](Meeting::board_watch_is_over) |

use std::collections::HashMap;

use phone_link::{
    ComputerId, Event, FonsoNumber, Rank, ReadingId, Refusal, Thing, Wanted, WatchEnd,
};
use phone_views::{
    BoardNews, BoardSaid, ComputerKey, DockCommand, FonsoId, Input, Millis, Now, UnreadKind,
};

use super::{Meeting, Place, Reading, Watch};
use crate::calls;
use crate::driver::Order;
use crate::kotlin::{Note, View};

/// Somebody who stands in the middle of the dock for so long is the one that the person wants. Until then the thumb may go on, and
/// nothing is asked of a computer for each of the twenty that can go by in a second.
const RESTS_AFTER: Millis = 300;

/// The neighbours' boards are read when the finger has rested for a second. The page counts as shown after [`RESTS_AFTER`], and this is
/// the rest of the second.
const LOOK_BESIDE_AFTER: Millis = 700;

/// What is remembered here between two calls.
pub(super) struct Boards {
    /// The Fonsos by their numbers for the keeper. A number is never used for another one.
    fonsos: Vec<FonsoId>,
    /// The number under which the board of a Fonso is kept while its page is shown.
    numbers: HashMap<FonsoId, FonsoNumber>,
    /// Whose board is kept up to date: the Fonso whose page is shown. While the dock moves it's still the one from before, because the
    /// thumb may come back, and closing a watch is a call, too.
    kept: Option<FonsoId>,
    /// The page is that of a Fonso who has just come into the middle of the dock.
    passing: Option<Passing>,
    /// From which computer the board of `kept` was last wanted.
    wanted_from: Option<ComputerKey>,
    /// The neighbours whose boards are to be read. Each time it's with a new number: the keeper lets go of a thing slowly,
    /// and one that it has read once isn't read again under the same.
    next: Vec<FonsoNumber>,
    /// When to look at the neighbours.
    look_beside_at: Option<Millis>,
    /// Android calls the network metered. It counts as that until somebody has said something else.
    is_metered: bool,
}

/// See [`Meeting::pass`].
#[derive(Clone, Copy)]
struct Passing {
    /// When it has rested, on the clock that only runs forward.
    until: Millis,
    /// Whether it's the chosen one then. Not when the person has picked another one meanwhile, for example by a tap on an alert.
    is_chosen_then: bool,
}

impl Boards {
    pub fn new() -> Self {
        Self {
            kept: None,
            passing: None,
            fonsos: Vec::new(),
            numbers: HashMap::new(),
            wanted_from: None,
            next: Vec::new(),
            look_beside_at: None,
            is_metered: true,
        }
    }

    fn number(&mut self, fonso: &FonsoId) -> FonsoNumber {
        if let Some(number) = self.numbers.get(fonso) {
            return *number;
        }
        let number = self.new_number(fonso);
        self.numbers.insert(fonso.clone(), number);
        number
    }

    fn new_number(&mut self, fonso: &FonsoId) -> FonsoNumber {
        self.fonsos.push(fonso.clone());
        FonsoNumber(u32::try_from(self.fonsos.len() - 1).unwrap_or(u32::MAX))
    }

    /// The Fonso whose board this thing is. `None` for every other thing.
    pub fn fonso(&self, thing: Thing) -> Option<&FonsoId> {
        let (Thing::Board(number) | Thing::NextBoard(number)) = thing else {
            return None;
        };
        self.fonsos.get(number.0 as usize)
    }
}

impl Meeting {
    // What the person looks at

    /// This Fonso has just come into the middle of the dock. Its page is shown at once with what the phone has. Nothing is asked and
    /// nothing is written before it has [come to rest](Self::comes_to_rest).
    pub fn pass(&mut self, fonso: FonsoId, now: Now) {
        let was_in_the_dock = matches!(self.view, View::Home | View::Fonso(_));
        let is_here = self.shown_fonso() == Some(&fonso);
        if is_here && (self.boards.passing.is_some() || self.views.chosen() == Some(&fonso)) {
            return;
        }
        if !was_in_the_dock {
            self.leave_the_permissions();
        }
        self.boards.passing = Some(Passing {
            until: now.steady.saturating_add(RESTS_AFTER),
            is_chosen_then: true,
        });
        self.boards.look_beside_at = None;
        // One that isn't on its way yet has nothing to ask any more.
        self.boards.next.clear();
        self.view = View::Fonso(fonso.clone());
        self.show(Input::Dock(DockCommand::Passes(fonso)), now);
        if !was_in_the_dock {
            // Another page was shown until now, and what it wanted isn't wanted any more.
            self.show_the_others(now);
            self.want();
            self.settle(now);
        }
    }

    /// When [`comes_to_rest`](Self::comes_to_rest) is due. In the back nobody needs its board, and it's found out at the return.
    pub(super) fn rests_at(&self) -> Option<Millis> {
        let is_front = matches!(self.place, Place::Front(_));
        let passing = self.boards.passing.filter(|_| is_front);
        passing.map(|passing| passing.until)
    }

    /// The thumb rests: from here on the page is like one that somebody has opened.
    pub(super) fn comes_to_rest(&mut self, now: Now) {
        if self.rests_at().is_none_or(|at| at > now.steady) {
            return;
        }
        self.choose_whom_it_stands_at(now);
        self.boards.passing = None;
        self.show_board(now);
        self.want();
    }

    /// Whoever does something else has stopped at the Fonso that stands in the middle, however short that was.
    pub(super) fn choose_whom_it_stands_at(&mut self, now: Now) {
        let is_chosen = self.boards.passing.is_some_and(|its| its.is_chosen_then);
        if is_chosen && let Some(fonso) = self.shown_fonso().cloned() {
            self.show(Input::Dock(DockCommand::Chosen(fonso)), now);
        }
    }

    /// The person has picked this Fonso, and not only by moving the dock.
    pub fn choose(&mut self, fonso: FonsoId, now: Now) {
        if let Some(passing) = &mut self.boards.passing {
            passing.is_chosen_then = false;
        }
        self.input(Input::Dock(DockCommand::Chosen(fonso)), now);
    }

    /// The page goes on to another one. Says whether the one before was only passed.
    pub(super) fn stops_passing(&mut self) -> bool {
        self.boards.passing.take().is_some()
    }

    /// The page that is shown is another one now.
    pub(super) fn show_board(&mut self, now: Now) {
        self.boards.next.clear();
        let fonso = self.shown_fonso().cloned();
        self.boards.kept.clone_from(&fonso);
        let look_at = now.steady.saturating_add(LOOK_BESIDE_AFTER);
        self.boards.look_beside_at = (!self.is_desk && fonso.is_some()).then_some(look_at);
        self.show(Input::Shown(fonso), now);
    }

    fn shown_fonso(&self) -> Option<&FonsoId> {
        match &self.view {
            View::Fonso(fonso) => Some(fonso),
            _ => self.board_beside_chat(),
        }
    }

    pub(super) fn shown_board_has_changed(&self) -> bool {
        self.boards.kept.as_ref() != self.shown_fonso()
    }

    /// Whether the network costs the person something.
    pub fn metered(&mut self, is_metered: bool, now: Now) {
        self.boards.is_metered = is_metered;
        if is_metered && !self.boards.next.is_empty() {
            self.boards.next.clear();
            self.want();
            self.settle(now);
        }
    }

    /// When [`look_beside`](Self::look_beside) is due. Never in the back, where nobody goes on to the next page.
    pub(super) fn looks_beside_at(&self) -> Option<Millis> {
        let is_front = matches!(self.place, Place::Front(_));
        self.boards.look_beside_at.filter(|_| is_front)
    }

    /// Has the neighbours' boards read, if they have changed, so that the next page shows today's board at once.
    pub(super) fn look_beside(&mut self, now: Now) {
        if self.looks_beside_at().is_none_or(|at| at > now.steady) {
            return;
        }
        self.boards.look_beside_at = None;
        let Some(fonso) = self.shown_fonso().filter(|_| !self.boards.is_metered) else {
            return;
        };
        let mut next = self.views.beside(fonso);
        next.retain(|fonso| self.views.board_has_changed(fonso));
        if !next.is_empty() {
            let numbers = next.iter().map(|fonso| self.boards.new_number(fonso));
            self.boards.next = numbers.collect();
            self.want();
        }
    }

    // What the keeper hears

    /// The number of the computer that has this Fonso now.
    fn id_with(&self, fonso: &FonsoId) -> Option<ComputerId> {
        let key = self.views.computer_of(fonso)?;
        self.find(&key).map(|computer| computer.id)
    }

    /// The boards that are needed now.
    pub(super) fn wanted_boards(&mut self) -> Vec<Wanted> {
        let shown = self.boards.kept.clone();
        self.boards.wanted_from = shown.as_ref().and_then(|its| self.views.computer_of(its));
        let mut wanted = Vec::new();
        if let Some(fonso) = shown
            && let Some(computer) = self.id_with(&fonso)
        {
            wanted.push(Wanted {
                computer,
                thing: Thing::Board(self.boards.number(&fonso)),
                rank: Rank::OnScreen,
            });
        }
        let next = self.boards.next.iter().filter_map(|number| {
            let thing = Thing::NextBoard(*number);
            Some(Wanted {
                computer: self.id_with(self.boards.fonso(thing)?)?,
                thing,
                rank: Rank::Rest,
            })
        });
        wanted.extend(next);
        wanted
    }

    /// Has the shown board read when its watch stands already, and what it said wasn't taken. A Fonso can go to another
    /// computer and come back while the first one is still watched. That one won't repeat its last word.
    pub(super) fn catch_up_with_the_board(&mut self) {
        let Some(fonso) = self.boards.kept.clone() else {
            return;
        };
        if !self.views.board_must_be_read(&fonso) {
            return;
        }
        let thing = Thing::Board(self.boards.number(&fonso));
        let is_under_way = self.readings.values().any(|reading| reading.thing == thing);
        if !is_under_way && let Some(id) = self.id_with(&fonso) {
            self.events.push_back(Event::MustRead(id, thing));
        }
    }

    /// Wants the shown board from another computer when the Fonso is on another one now. Says whether it is.
    pub(super) fn follow_the_fonso(&mut self) -> bool {
        let kept = self.boards.kept.as_ref();
        let on = kept.and_then(|fonso| self.views.computer_of(fonso));
        let has_moved = on != self.boards.wanted_from;
        if has_moved {
            self.want();
        }
        has_moved
    }

    // What the driver tells

    /// The time of day until which everything on this computer that is watched was surely so, if somebody can say: now, as
    /// long as the app is [surely awake](Meeting::is_surely_awake), because something different would have been told.
    ///
    /// In the back Android can stop the app at any moment, so there nobody can say, and what was so when it left the front
    /// was noted then.
    fn lived_until(&self, computer: &ComputerKey, now: Now) -> Option<Millis> {
        let computer = self.find(computer)?;
        let lives = computer.session.is_some() && computer.has_spoken;
        let is_front = matches!(self.place, Place::Front(_));
        (lives && is_front && self.is_surely_awake(now)).then_some(now.real)
    }

    fn board(&mut self, computer: &ComputerKey, fonso: FonsoId, news: BoardNews, now: Now) {
        let computer = computer.clone();
        let news = Input::Board {
            computer,
            fonso,
            news,
        };
        self.show(news, now);
    }

    /// The same for news that are worth something to the keeper. Notes what couldn't be read.
    fn board_said(
        &mut self,
        computer: &ComputerKey,
        fonso: FonsoId,
        news: BoardNews,
        now: Now,
    ) -> BoardSaid {
        let kind = match news {
            BoardNews::Notice { .. } => UnreadKind::Notice,
            _ => UnreadKind::Answer,
        };
        let news = Input::Board {
            computer: computer.clone(),
            fonso,
            news,
        };
        let mut output = self.views.handle(news, now);
        let said = output.board.take().unwrap_or(BoardSaid::Right);
        self.listen(output);
        if let BoardSaid::Unreadable(reason) = &said {
            (self.record)(Note::UnreadableBoard {
                computer: computer.clone(),
                kind,
                reason: reason.clone(),
            });
        }
        said
    }

    pub(super) fn board_noticed(
        &mut self,
        id: phone_link::WatchId,
        (computer, fonso): (ComputerKey, FonsoId),
        opened_at: Millis,
        body: Vec<u8>,
        now: Now,
    ) {
        let notice = BoardNews::Notice {
            opened_at,
            lived_until: self.lived_until(&computer, now),
            body,
        };
        let event = match self.board_said(&computer, fonso, notice, now) {
            BoardSaid::Right => Event::NothingNew(id),
            BoardSaid::MustBeRead => Event::Notice(id),
            BoardSaid::Unreadable(_) => Event::UnreadableNotice(id),
        };
        self.tell(event, now);
    }

    /// Everything about a watch of a board that is over by itself or was closed. The end of a session is told for all
    /// boards at once.
    pub(super) fn board_watch_is_over(&mut self, watch: &Watch, end: Option<WatchEnd>, now: Now) {
        let Some(fonso) = self.boards.fonso(watch.thing).cloned() else {
            return;
        };
        let lived_until = self.lived_until(&watch.computer, now);
        let over = BoardNews::Over { lived_until };
        self.board(&watch.computer, fonso.clone(), over, now);
        if end == Some(WatchEnd::NotAllowed) {
            self.board(&watch.computer, fonso, BoardNews::NotOffered, now);
        }
    }

    /// The watches of all boards that are open stand until now. To be said while that can still be known.
    pub(super) fn boards_stand(&mut self, now: Now) {
        let watches = self.watches.values().filter_map(|watch| {
            let fonso = self.boards.fonso(watch.thing)?.clone();
            let lived_until = self.lived_until(&watch.computer, now)?;
            Some((watch.computer.clone(), fonso, lived_until))
        });
        for (computer, fonso, lived_until) in watches.collect::<Vec<_>>() {
            self.board(&computer, fonso, BoardNews::Stands { lived_until }, now);
        }
    }

    /// The session with this computer is about to be forgotten.
    pub(super) fn board_session_is_over(&mut self, computer: &ComputerKey, now: Now) {
        let over = Input::BoardsOver {
            computer: computer.clone(),
            lived_until: self.lived_until(computer, now),
        };
        self.show(over, now);
    }

    pub(super) fn read_board(
        &mut self,
        id: ReadingId,
        (computer, thing): (ComputerId, Thing),
        fonso: &FonsoId,
        patience: Millis,
        now: Now,
    ) {
        let Some((key, link, session)) = self.linked_computer(computer) else {
            return;
        };
        if let Thing::NextBoard(number) = thing
            && !self.boards.next.contains(&number)
        {
            // It was wanted a moment ago, and the network may be another one by now.
            return self.events.push_back(Event::NothingToRead(id));
        }
        if self.is_desk && self.boards.kept.as_ref() != Some(fonso) {
            // A watch can still hear a change after the board is hidden. Keep the notice so the next opening reads the board.
            return self.events.push_back(Event::NothingToRead(id));
        }
        let asked = self.views.begin_board(&key, fonso, now);
        let call = calls::read_board(thing, fonso, asked.if_version());
        let reading = Reading {
            computer: key,
            thing,
            link,
            session,
            asked_at: now.real,
            asked: None,
            board: Some(asked),
            page: None,
            begun: now.steady,
            next: None,
            then: None,
            pairing: None,
        };
        self.readings.insert(id, reading);
        self.order(Order::Read {
            reading: id,
            session,
            calls: vec![call],
            patience,
        });
    }

    pub(super) fn board_answered(
        &mut self,
        id: ReadingId,
        reading: Reading,
        bodies: Vec<Vec<u8>>,
        now: Now,
    ) {
        let fonso = self.boards.fonso(reading.thing).cloned();
        let (Some(fonso), Some(asked)) = (fonso, reading.board) else {
            return self.tell(Event::Answered(id), now);
        };
        let answer = BoardNews::Answer {
            asked,
            // Nobody can read an answer without a body, and that is what becomes of it.
            body: bodies.into_iter().next().unwrap_or_default(),
        };
        let event = match self.board_said(&reading.computer, fonso, answer, now) {
            BoardSaid::Unreadable(_) => Event::Failed(id),
            BoardSaid::Right | BoardSaid::MustBeRead => Event::Answered(id),
        };
        self.has_looked_beside(reading.thing);
        self.tell(event, now);
    }

    /// A reading has brought nothing. `refusal` says why, if the computer has said anything.
    pub(super) fn board_failed(&mut self, reading: &Reading, refusal: Option<Refusal>, now: Now) {
        let Some(fonso) = self.boards.fonso(reading.thing).cloned() else {
            return;
        };
        self.has_looked_beside(reading.thing);
        // Of the neighbours nobody hears it. When the person goes there, the page finds out by itself.
        if let Thing::Board(_) = reading.thing {
            let news = match refusal {
                Some(Refusal::NotAllowed) => BoardNews::NotOffered,
                Some(Refusal::TooLarge) => BoardNews::TooLarge,
                Some(
                    Refusal::Updating
                    | Refusal::Restoring
                    | Refusal::NotUnderstood
                    | Refusal::NotNow,
                )
                | None => BoardNews::Failed,
            };
            self.board(&reading.computer, fonso, news, now);
        }
    }

    /// A neighbour's board is asked for once, whatever comes of it.
    fn has_looked_beside(&mut self, thing: Thing) {
        if let Thing::NextBoard(number) = thing {
            self.boards.next.retain(|its| *its != number);
            self.want();
        }
    }
}
