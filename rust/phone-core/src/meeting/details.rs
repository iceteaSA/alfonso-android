//! The history of the Fonso whose page is shown. It's read while somebody looks, and never watched.
//!
//! | From | To | Rule | In |
//! |---|---|---|---|
//! | the page that is shown | keeper `Wanted` | the history, from the computer that has the Fonso now. The keeper reads it at once and then every minute | [`wanted_history`](Meeting::wanted_history) |
//! | pages: what the list of Fonsos says of this one has changed | keeper `MustRead` | ten seconds after the last reading at the earliest | [`follow_the_history`](Meeting::follow_the_history) |
//! | the person pulls the page down | keeper `MustRead` | at once | [`on_details`](Meeting::on_details) |
//! | keeper `Read` | driver | what the pages want to know. Nothing, while the same question is on its way as a look | [`read_history`](Meeting::read_history) |
//! | driver: a reading was refused, because the computer can't make sense of it | pages, then driver | what the pages ask instead is the next page of the same reading | [`history_refused`](Meeting::history_refused) |
//! | the person wants older rows, only one kind of work, or the whole request of one piece of work | driver, as a look | it takes one of the driver's places at once | [`look_into_the_history`](Meeting::look_into_the_history) |
//! | the page of a call in the open chat names a work that nobody knows | driver, as the last of all that waits | the same question, once in a minute | [`reads_the_works_of`](Meeting::reads_the_works_of) |
//! | driver `Looked` | pages | when it was for the newest page and brought nothing, the keeper hears `MustRead` | [`history_looked`](Meeting::history_looked) |

use std::collections::HashMap;

use phone_changes::Answer;
use phone_documents::Rank as Turn;
use phone_feature::{Offer, OpenWork, WorkKey};
use phone_link::{
    ComputerId, Event, FonsoNumber, Rank, ReadingId, Refusal, RefusalDetail, Thing, Wanted,
};
use phone_views::{
    ComputerKey, FonsoId, HistoryAsk, HistoryAsked, HistoryNews, HistorySaid, Input, Millis, Now,
    OnDetails,
};
use phone_wire::services::{AFT, PREFRONTAL};

use super::{Meeting, OfAPage, Reading};
use crate::calls::Call;
use crate::driver::{LookNumber, Order};
use crate::features::Features;
use crate::kotlin::{Note, View};

/// Two readings because of a change are at least this far apart. What the list of Fonsos says of one that works changes every
/// few seconds, and a history is ten times as large as that.
const APART: Millis = 10_000;

/// The person waits for a look, and after this time they have gone on or tap once more.
const LOOK: Millis = 30_000;

/// What is remembered here between two calls.
#[derive(Default)]
pub(super) struct Histories {
    /// The Fonsos by their numbers for the keeper. A number is never used for another one.
    fonsos: Vec<FonsoId>,
    /// From which computer the shown history was last wanted.
    wanted_from: Option<ComputerKey>,
    /// When the newest page of the shown history was last asked for.
    read_at: Option<Millis>,
    /// When it's read again, because the list of Fonsos says something else of this one.
    read_again_at: Option<Millis>,
    /// The keeper has heard that the history must be read, and hasn't begun yet. It may have to wait, for a session or behind
    /// other readings, and hearing it again wouldn't make it any sooner.
    is_owed: bool,
    looks: HashMap<LookNumber, (ComputerKey, HistoryAsked, For)>,
}

/// Who waits for a look.
#[derive(Clone, Copy, PartialEq, Eq)]
enum For {
    /// The person, on the page of the history.
    ThePage,
    /// The page of a call in a chat. It only lacks a button, so it lets everything else go first, and nobody tries it again.
    AButton,
}

impl Histories {
    fn number(&mut self, fonso: &FonsoId) -> FonsoNumber {
        let place = self.fonsos.iter().position(|its| its == fonso);
        let place = place.unwrap_or_else(|| {
            self.fonsos.push(fonso.clone());
            self.fonsos.len() - 1
        });
        FonsoNumber(u32::try_from(place).unwrap_or(u32::MAX))
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.read_again_at
    }
}

fn call(ask: HistoryAsk) -> Call {
    Call {
        service: PREFRONTAL,
        operation: ask.operation,
        params: ask.params,
    }
}

/// What a refusal means for a history.
fn meaning(refusal: Refusal) -> HistoryNews {
    match refusal {
        Refusal::NotUnderstood => HistoryNews::NotUnderstood,
        Refusal::TooLarge => HistoryNews::TooLarge,
        Refusal::NotAllowed => HistoryNews::NotOffered,
        Refusal::Updating | Refusal::Restoring | Refusal::NotNow => HistoryNews::Failed,
    }
}

impl Meeting {
    // What the person looks at

    /// The page that is shown is another one now.
    pub(super) fn show_details(&mut self, now: Now) {
        self.histories.read_at = None;
        self.histories.read_again_at = None;
        self.histories.is_owed = false;
        self.show(Input::ShownDetails(self.shown_history().cloned()), now);
    }

    fn shown_history(&self) -> Option<&FonsoId> {
        match &self.view {
            View::Details(fonso) => Some(fonso),
            _ => None,
        }
    }

    /// Keep the feature and card on the same reading, even while the feature is on top.
    pub(crate) fn open_work_for_features(&self) -> Option<OpenWork> {
        let fonso = self.shown_history()?;
        let card = self.views.open_work(fonso)?;
        Some(OpenWork {
            computer: self.views.computer_of_open_work(fonso),
            fonso: fonso.clone(),
            key: card.row.key.clone(),
            execution: card.execution.clone(),
            doing: card.row.doing.clone(),
        })
    }

    pub(crate) fn reads_open_work(&mut self, fonso: &FonsoId, work: &WorkKey) {
        if self.shown_history() == Some(fonso)
            && self
                .views
                .open_work(fonso)
                .is_some_and(|card| &card.row.key == work)
        {
            self.must_read_the_history();
        }
    }

    /// Only the Fonso's current computer can say whether the tab is offered; the list need not be open.
    pub(crate) fn look_at_shells_offer(&mut self, features: &Features) {
        let Some(fonso) = self.shown_history() else {
            return;
        };
        let session = self.views.computer_of(fonso).and_then(|key| {
            let computer = self.find(&key)?;
            self.session_for_all(computer.id, computer.session)
                .map(|id| id.0)
        });
        let offered = match features.offered_in(session).offers.of(AFT, "shells.list") {
            Offer::Yes => Some(true),
            Offer::No => Some(false),
            Offer::NotKnownYet => None,
        };
        if let Some(view) = self.views.set_shells_offered(offered)
            && !self.has_news(&view)
        {
            self.news.push(view);
        }
    }

    /// The history has the work itself; the current computer facts say which remedies can be opened.
    pub(crate) fn look_at_work_causes(&mut self, features: &Features, now: Now) {
        let Some(computer) = self.views.details_cause_computer().cloned() else {
            return;
        };
        let facts = features.facts();
        let names = phone_feature::causes::KnownNames::new(facts, &computer);
        let view = names.view(PREFRONTAL);
        let (clock_ahead, may_install) = (view.clock_ahead, view.may_install);
        if let Some(view) = self.views.set_details_cause_options(
            computer,
            facts.app_version.clone(),
            clock_ahead,
            may_install,
            now,
        ) && !self.has_news(&view)
        {
            self.news.push(view);
        }
    }

    /// The person has done something on the page of this Fonso's history. If another page is shown by now, they have gone on.
    pub fn on_details(&mut self, fonso: &FonsoId, what: OnDetails, now: Now) {
        if self.shown_history() != Some(fonso) {
            return;
        }
        if what == OnDetails::ReadAnew {
            self.must_read_the_history();
        } else {
            self.history(Input::OnDetails(what), now);
        }
        self.settle(now);
    }

    // What the keeper hears

    pub(super) fn wanted_history(&mut self) -> Option<Wanted> {
        let fonso = self.shown_history().cloned();
        let key = fonso.as_ref().and_then(|its| self.views.computer_of(its));
        self.histories.wanted_from.clone_from(&key);
        let computer = self.find(&key?)?.id;
        Some(Wanted {
            computer,
            thing: Thing::Details(self.histories.number(&fonso?)),
            rank: Rank::OnScreen,
        })
    }

    fn must_read_the_history(&mut self) {
        let Some(fonso) = self.shown_history().cloned() else {
            return;
        };
        let key = self.views.computer_of(&fonso);
        let id = key.and_then(|key| self.find(&key)).map(|its| its.id);
        if let Some(id) = id {
            let thing = Thing::Details(self.histories.number(&fonso));
            self.events.push_back(Event::MustRead(id, thing));
        }
    }

    /// Wants the shown history from another computer when the Fonso is on another one now, and notes when it has to be read
    /// because something is different. Says whether the keeper has to hear something.
    pub(super) fn follow_the_history(&mut self, now: Now) -> bool {
        let Some(fonso) = self.shown_history() else {
            return false;
        };
        let has_moved = self.views.computer_of(fonso) != self.histories.wanted_from;
        let is_noted = self.histories.read_again_at.is_some() || self.histories.is_owed;
        if !is_noted && self.views.history_is_outdated(fonso) {
            let earliest = (self.histories.read_at).map(|at| at.saturating_add(APART));
            self.histories.read_again_at = Some(earliest.unwrap_or(now.steady).max(now.steady));
        }
        if has_moved {
            self.want();
        }
        has_moved
    }

    /// Reads the shown history again if that is due.
    pub(super) fn look_at_the_history_again(&mut self, now: Now) {
        let is_due = |at: &mut Millis| *at <= now.steady;
        if self.histories.read_again_at.take_if(is_due).is_some() {
            self.histories.is_owed = true;
            self.must_read_the_history();
        }
    }

    pub(super) fn read_history(
        &mut self,
        id: ReadingId,
        (computer, thing): (ComputerId, Thing),
        number: FonsoNumber,
        patience: Millis,
        now: Now,
    ) {
        let Some((key, link, session)) = self.linked_computer(computer) else {
            return;
        };
        let fonso = self.histories.fonsos.get(number.0 as usize).cloned();
        let ask = fonso.and_then(|fonso| {
            if self.shown_history() == Some(&fonso) {
                self.histories.read_at = Some(now.steady);
                self.histories.read_again_at = None;
                self.histories.is_owed = false;
            }
            self.views.newest_history(&key, &fonso, now)
        });
        let Some(ask) = ask else {
            // The same is on its way as a look, for example because the person has chosen another kind of work.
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
            page: Some(OfAPage::History(ask.asked)),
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
        // That it's being read is news for the page.
        self.show(Input::Tick, now);
    }

    // What the driver tells

    /// Gives something about a history to the pages, and has asked what they want to know because of it.
    fn history(&mut self, input: Input, now: Now) -> HistorySaid {
        let computer = match &input {
            Input::History { computer, .. } => Some(computer.clone()),
            _ => None,
        };
        let mut output = self.views.handle(input, now);
        let said = output.history.take().unwrap_or(HistorySaid::Taken);
        let asks = std::mem::take(&mut output.asks);
        self.listen(output);
        if let (HistorySaid::Unreadable(reason), Some(computer)) = (&said, computer) {
            let reason = reason.clone();
            (self.record)(Note::UnreadableHistory { computer, reason });
        }
        for ask in asks {
            self.look_into_the_history(ask, For::ThePage, now);
        }
        said
    }

    fn history_hears(
        &mut self,
        computer: &ComputerKey,
        asked: HistoryAsked,
        news: HistoryNews,
        now: Now,
    ) -> HistorySaid {
        let computer = computer.clone();
        let input = Input::History {
            computer,
            asked,
            news,
        };
        self.history(input, now)
    }

    pub(super) fn history_answered(
        &mut self,
        id: ReadingId,
        reading: &Reading,
        asked: HistoryAsked,
        bodies: Vec<Vec<u8>>,
        now: Now,
    ) {
        let body = bodies.into_iter().next().unwrap_or_default();
        let answer = HistoryNews::Answer(body);
        let said = self.history_hears(&reading.computer, asked, answer, now);
        let event = match said {
            HistorySaid::Unreadable(_) => Event::Failed(id),
            _ => Event::Answered(id),
        };
        self.tell(event, now);
    }

    pub(super) fn history_refused(
        &mut self,
        id: ReadingId,
        mut reading: Reading,
        asked: HistoryAsked,
        refusal: Refusal,
        now: Now,
    ) {
        let said = self.history_hears(&reading.computer, asked, meaning(refusal), now);
        let event = match said {
            HistorySaid::AskThis(ask) => {
                reading.page = Some(OfAPage::History(ask.asked));
                reading.then = Some(call(ask));
                self.readings.insert(id, reading);
                Event::AnsweredInPart(id)
            }
            HistorySaid::Taken => Event::Answered(id),
            _ => Event::Refused(id, refusal),
        };
        self.tell(event, now);
    }

    /// A reading has brought nothing. Without `is_tried_again`, nobody waits for it any more.
    pub(super) fn history_brought_nothing(
        &mut self,
        computer: &ComputerKey,
        asked: HistoryAsked,
        is_tried_again: bool,
        now: Now,
    ) {
        let news = if is_tried_again {
            HistoryNews::Failed
        } else {
            HistoryNews::GaveUp
        };
        self.history_hears(computer, asked, news, now);
    }

    /// The page of a call in the open chat names a work of this Fonso, and only one that the page of the history could show has a button there.
    /// So the newest page is read, if that wasn't done a moment ago. When it brings nothing, there's no button.
    pub fn reads_the_works_of(&mut self, fonso: &FonsoId, now: Now) {
        if let Some(ask) = self.views.ask_for_the_works(fonso, now) {
            self.look_into_the_history(ask, For::AButton, now);
        }
    }

    fn look_into_the_history(&mut self, ask: HistoryAsk, who: For, now: Now) {
        if !self.is_linked() {
            // Nothing is connected yet, so no answer to this question would ever come. Once something is, the newest page is
            // read anyway.
            self.history_brought_nothing(&ask.computer, ask.asked, false, now);
            return;
        }
        let look = self.faces.next_look();
        let computer = ask.computer.clone();
        (self.histories.looks).insert(look, (computer.clone(), ask.asked, who));
        self.order(match who {
            For::ThePage => Order::Look {
                look,
                computer,
                call: call(ask),
                time: LOOK,
            },
            For::AButton => Order::Fetch {
                look,
                computer,
                call: call(ask),
                time: LOOK,
                rank: Turn::Small,
            },
        });
    }

    pub(super) fn looks_into_a_history(&self, look: LookNumber) -> bool {
        self.histories.looks.contains_key(&look)
    }

    pub(super) fn history_looked(&mut self, look: LookNumber, answer: Option<Answer>, now: Now) {
        let Some((computer, asked, who)) = self.histories.looks.remove(&look) else {
            return;
        };
        let news = match answer {
            Some(Answer::Body(body)) => HistoryNews::Answer(body),
            Some(Answer::Refused { code, .. }) => {
                meaning(Refusal::from_word(&code, RefusalDetail::default()))
            }
            None => HistoryNews::Failed,
        };
        match self.history_hears(&computer, asked, news, now) {
            HistorySaid::Taken => {}
            HistorySaid::AskThis(ask) => self.look_into_the_history(ask, who, now),
            HistorySaid::Unreadable(_) | HistorySaid::Nothing
                if asked.is_newest() && who == For::ThePage =>
            {
                // The page still waits for its newest rows, and only the keeper knows when to try again.
                self.must_read_the_history();
            }
            HistorySaid::Unreadable(_) | HistorySaid::Nothing => {}
        }
        self.settle(now);
    }
}
