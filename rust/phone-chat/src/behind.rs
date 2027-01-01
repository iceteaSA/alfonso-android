//! What the person opens over the chat: a step of the work, and the search.
//!
//! The chat underneath knows nothing of them, and goes on as if they weren't there. They read what it holds and never change it,
//! and when one is closed, nothing is asked for it any more.

use std::collections::BTreeMap;

use alfonso_chat::clock::Zone;
use phone_display::{ChatId, Event, Needs, Page};

use crate::events::{Address, ComputerId, Failure, Millis, Number, PageId};
use crate::known::Known;
use crate::runner;
use crate::search::{SearchAct, Searching};
use crate::step::{Around, Source, StepAct, Steps};
use crate::turn::Turn;

#[derive(Default)]
pub(crate) struct Behind {
    pub step: Option<Steps>,
    pub search: Option<Searching>,
    /// Who runs the chat. The search has to say it.
    runner: runner::Finding,
    is_in_back: bool,
    /// The chat over which the cards know a page.
    page_of: Option<ChatId>,
}

impl Behind {
    /// The chat was left, so everything over it goes.
    pub fn close(&mut self, turn: &mut Turn) {
        self.close_step(turn);
        self.close_search(turn);
    }

    fn close_step(&mut self, turn: &mut Turn) {
        if let Some(step) = self.step.take() {
            step.close(turn);
        }
    }

    fn close_search(&mut self, turn: &mut Turn) {
        if let Some(search) = self.search.take() {
            search.close(turn);
        }
        std::mem::take(&mut self.runner).close(turn);
    }

    /* ------------------------------------------------------------ the person */

    pub fn step(&mut self, act: StepAct, page: &PageId, source: Source, turn: &mut Turn) {
        match act {
            StepAct::Open { call } => match &mut self.step {
                Some(step) => step.go_to(&call, source, turn),
                open => {
                    *open = Steps::open(page.clone(), &call, source);
                    if let Some(step) = open.as_mut().filter(|_| self.is_in_back) {
                        step.back(turn);
                    }
                }
            },
            StepAct::Next | StepAct::Before => {
                if let Some(step) = &mut self.step {
                    step.go(act == StepAct::Next, source, turn);
                }
            }
            StepAct::Again => {
                if let Some(step) = &mut self.step {
                    step.again();
                }
            }
            StepAct::Closed => self.close_step(turn),
        }
    }

    pub fn search(&mut self, act: SearchAct, of: &PageId, turn: &mut Turn) {
        match (act, &mut self.search) {
            (SearchAct::Open(page), None) if page == *of => {
                let mut search = Searching::new();
                if self.is_in_back {
                    search.back(turn);
                }
                self.search = Some(search);
            }
            (SearchAct::Types(query), Some(search)) => search.types(&query, turn),
            (SearchAct::More, Some(search)) => search.more(),
            (SearchAct::Again, Some(search)) => search.again(),
            (SearchAct::Covered(true), Some(search)) => {
                self.runner.session(turn);
                search.covered(turn);
            }
            (SearchAct::Covered(false), Some(search)) => search.uncovered(),
            (SearchAct::Closed, _) => self.close_search(turn),
            _ => {}
        }
    }

    /* ------------------------------------------------------- after each event */

    /// Brings what is open up to date with the chat.
    pub fn after(&mut self, chat: Option<Source>, turn: &mut Turn) {
        if self.step.is_none() && self.search.is_none() {
            return;
        }
        let Some(source) = chat else {
            self.close(turn);
            return;
        };
        if let Some(step) = &mut self.step {
            step.after(source, turn);
        }
        if let Some(search) = &mut self.search {
            if !search.is_resting() {
                self.runner.after(source.at, turn);
            }
            search.after(source.at, self.runner.name(), turn);
        }
    }

    /* ------------------------------------------------------------ the card */

    /// What the cards have to hear about the open page, if that's new.
    pub fn tells_of_card(
        &mut self,
        around: Around,
        source: Source,
        zone: impl Fn(Zone) -> String,
    ) -> Vec<Event> {
        let Some(step) = &mut self.step else {
            let before = self.page_of.take();
            return before
                .map(|chat| Event::Page(chat, None))
                .into_iter()
                .collect();
        };
        let is_untold = step.is_untold();
        let Some(page) = step.tells_of_card(around.clone(), source, zone) else {
            return Vec::new();
        };
        let mut events = Vec::new();
        if is_untold {
            // It can be the same call once more, and then the cards would only say what is new since the last time.
            events.extend(self.page_of.take().map(|chat| Event::Page(chat, None)));
        }
        self.page_of = Some(around.chat.clone());
        events.push(Event::Page(around.chat.clone(), Some(Box::new(page))));
        events
    }

    pub fn takes_needs(&mut self, needs: Needs) {
        if let Some(step) = &mut self.step {
            step.takes_needs(needs);
        }
    }

    /// Asks for what the maker's page reads beside the call.
    pub fn asks_for_the_maker(&mut self, turn: &mut Turn) {
        if let Some(step) = &mut self.step {
            step.asks_for_the_maker(turn);
        }
    }

    pub fn takes_a_card(&mut self, page: Page, names: BTreeMap<String, String>, known: &Known) {
        if let Some(step) = &mut self.step {
            step.takes_a_card(page, names, known);
        }
    }

    pub fn has_no_cards(&mut self) {
        if let Some(step) = &mut self.step {
            step.has_no_cards();
        }
    }

    /// Whether the page of the open step names a work that nobody has told of.
    pub fn wants_the_works(&mut self) -> bool {
        (self.step.as_mut()).is_some_and(Steps::wants_the_works)
    }

    pub fn is_told_names(&mut self, known: &Known) {
        if let Some(step) = &mut self.step {
            step.is_told_names(known);
        }
    }

    /// The session with a computer is over, or there's a new one. `at` is where the chat is.
    pub fn session(&mut self, computer: ComputerId, at: Option<&Address>, turn: &mut Turn) {
        if at.and_then(|at| at.computer) != Some(computer) {
            return;
        }
        self.runner.session(turn);
        if let Some(step) = &mut self.step {
            step.session(turn);
        }
        if let Some(search) = &mut self.search {
            search.session(turn);
        }
    }

    /// The app goes to the back. What is open keeps what it has, and asks for nothing until the app is in front again.
    pub fn back(&mut self, turn: &mut Turn) {
        self.is_in_back = true;
        self.runner.session(turn);
        if let Some(step) = &mut self.step {
            step.back(turn);
        }
        if let Some(search) = &mut self.search {
            search.back(turn);
        }
    }

    pub fn front(&mut self, turn: &mut Turn) {
        self.is_in_back = false;
        if let Some(step) = &mut self.step {
            step.front(turn);
        }
        if let Some(search) = &mut self.search {
            search.front(turn);
        }
    }

    pub fn tick(&mut self, turn: &mut Turn) {
        self.runner.tick(turn);
        if let Some(step) = &mut self.step {
            step.tick(turn);
        }
        if let Some(search) = &mut self.search {
            search.tick(turn);
        }
    }

    /// Hands an answer to whoever has asked, and says whether it was one of these.
    pub fn answer(
        &mut self,
        number: Number,
        result: &Result<Vec<u8>, Failure>,
        turn: &mut Turn,
    ) -> bool {
        self.runner.answer(number, result, turn)
            || (self.step.as_mut()).is_some_and(|step| step.answer(number, result, turn))
            || (self.search.as_mut()).is_some_and(|search| search.answer(number, result, turn))
    }

    pub fn too_slow(&mut self, number: Number, turn: &mut Turn) -> bool {
        self.runner.too_slow(number, turn)
            || (self.step.as_mut()).is_some_and(|step| step.too_slow(number, turn))
            || (self.search.as_mut()).is_some_and(|search| search.too_slow(number, turn))
    }

    pub fn notice(&mut self, number: Number, body: &[u8], turn: &mut Turn) -> bool {
        (self.step.as_mut()).is_some_and(|step| step.notice(number, body, turn))
    }

    pub fn watch_ended(
        &mut self,
        number: Number,
        result: &Result<(), Failure>,
        turn: &mut Turn,
    ) -> bool {
        (self.step.as_mut()).is_some_and(|step| step.watch_ended(number, result, turn))
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let step = self.step.as_ref().and_then(Steps::wake_at);
        let search = self.search.as_ref().and_then(Searching::wake_at);
        let asks = (self.search.as_ref()).filter(|search| !search.is_resting());
        let runner = asks.and_then(|_| self.runner.wake_at());
        step.into_iter().chain(search).chain(runner).min()
    }
}
