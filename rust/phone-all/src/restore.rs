//! Connects the restore card to the session of the computer whose page is open.

use std::sync::Arc;

use phone_feature::causes::KnownNames;
use phone_feature::{
    Call, Change, ComputerId, ComputerKey, Event, Facts, Feature, Lane, Millis, Now, Number,
    Numbers, Offer, Order, PageNumber, Random, Reach, Session, Tap, TapEnd,
};
use phone_restore::{Causes, End, Order as Wants, READ, Restore as Rules, Source, TODO_SET, WATCH};
pub mod view;
use phone_wire::services::CALLOSUM;
use serde_json::json;
use view::{Checklist, Notice, Run};

const PATIENCE: Millis = 20_000;
type Orders = Vec<Order<OpenRestore, RestorePage>>;

/// Open the restore card alongside this computer's page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenRestore {
    /// Whose computer page is open.
    pub computer: ComputerKey,
}

/// Set the task's box to the requested value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnRestore {
    /// Press a task's box, including taking a tick back.
    SetDone {
        /// The checklist on which the person saw this row.
        run: String,
        /// The task id that was shown.
        id: String,
        /// Whether the person wants it ticked.
        done: bool,
    },
}

/// The restore card and the result of a tap, for one open computer page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestorePage {
    /// The computer whose page is open.
    pub computer: ComputerKey,
    /// The restore itself. Without one there's nothing to draw above the tasks.
    pub run: Option<Arc<Run>>,
    /// What is left to do. It can stay after the run is gone, and can belong to another one.
    pub checklist: Option<Arc<Checklist>>,
    /// What went wrong with a tick, if anything.
    pub notice: Option<Arc<Notice>>,
}

/// Applies the restore rules for as long as a computer's page is open.
#[derive(Debug, Default)]
pub struct Restore {
    page: Option<Opened>,
    numbers: Numbers<Request>,
}

#[derive(Debug, PartialEq)]
enum Request {
    Read(u64),
    Watch(u64),
    Tap(PageNumber, ComputerKey, u64),
}

#[derive(Debug)]
struct Opened {
    number: PageNumber,
    computer: ComputerKey,
    link: Option<(ComputerId, Session)>,
    reading: Option<Number>,
    rules: Rules,
    shown: Option<RestorePage>,
}

impl Restore {
    fn sync(&mut self, facts: &Facts, out: &mut Orders) {
        let Some(page) = &mut self.page else { return };
        let computer = facts.computer_with_key(&page.computer);
        let link = computer.and_then(|c| Some((c.id, c.session?)));
        let offer = |op| computer.map_or(Offer::No, |c| c.offers.of(CALLOSUM, op));
        let online = facts.in_front
            && link.is_some()
            && computer.is_some_and(|c| c.reach == Reach::Answering);
        let source = (online && offer(READ) == Offer::Yes).then(|| {
            if offer(WATCH) == Offer::Yes {
                Source::Watch
            } else {
                Source::Read
            }
        });
        let new_session = page.link != link;
        page.link = link;
        let wants = page.rules.connection(
            source,
            offer(READ) == Offer::No,
            offer(TODO_SET) == Offer::Yes,
            new_session,
        );
        self.orders(wants, out);
    }

    fn stop(&mut self, out: &mut Orders) {
        if let Some(number) = self.page.as_mut().and_then(|page| page.reading.take()) {
            self.numbers.take(number);
            out.push(Order::Forget(number));
        }
    }

    fn orders(&mut self, wants: impl IntoIterator<Item = Wants>, out: &mut Orders) {
        let call = |operation, params| Call {
            service: CALLOSUM,
            operation,
            params,
        };
        for want in wants {
            let Some(page) = &mut self.page else { return };
            match want {
                Wants::Stop => self.stop(out),
                Wants::Read { number: local } | Wants::Watch { number: local } => {
                    let Some((_, session)) = page.link else {
                        continue;
                    };
                    let order = if matches!(want, Wants::Read { .. }) {
                        let number = self.numbers.give(Request::Read(local));
                        page.reading = Some(number);
                        Order::Ask {
                            number,
                            session,
                            call: call(READ, "{}".into()),
                            patience: PATIENCE,
                        }
                    } else {
                        let number = self.numbers.give(Request::Watch(local));
                        page.reading = Some(number);
                        Order::Watch {
                            number,
                            session,
                            call: call(WATCH, "{}".into()),
                        }
                    };
                    out.push(order);
                }
                Wants::Tick { number, key, done } => {
                    let id = key.id();
                    let Some((computer, _)) = page.link else {
                        continue;
                    };
                    out.push(Order::Tap(Tap {
                        number: self.numbers.give(Request::Tap(
                            page.number,
                            page.computer.clone(),
                            number,
                        )),
                        computer,
                        change: Change::Call {
                            expects: &[],
                            call: call(TODO_SET, json!({"id": id, "done": done}).to_string()),
                            lane: Lane::InTurn("todo".into()),
                            check: None,
                        },
                        until: None,
                    }));
                }
            }
        }
    }

    fn show(&mut self, facts: &Facts, out: &mut Orders) {
        let Some(page) = &mut self.page else { return };
        let names = KnownNames::new(facts, &page.computer);
        // A cause doesn't have to name the module it is about. Then it is about the one that answered, and the shared sentences assume the same.
        let view = names.view(CALLOSUM);
        let card = page.rules.card();
        let (notice, refused) = page.rules.notice();
        let words = restore_words::computer(
            card.as_ref(),
            (notice, refused.as_ref()),
            view.language,
            view.computer,
            &names,
        );
        let its = view::shown(words, card.as_ref(), refused.as_ref(), &view);
        let shown = RestorePage {
            computer: page.computer.clone(),
            run: its.run.map(Arc::new),
            checklist: its.checklist.map(Arc::new),
            notice: its.notice.map(Arc::new),
        };
        if page.shown.as_ref() != Some(&shown) {
            page.shown = Some(shown.clone());
            out.push(Order::Shows(page.number, shown));
        }
    }
}

impl Feature for Restore {
    const NAME: &'static str = "restore";
    const CHANGES: &'static [(&'static str, &'static str)] = &[(CALLOSUM, TODO_SET)];
    const KEEPS: usize = 0;
    type Open = OpenRestore;
    type Input = OnRestore;
    type Page = RestorePage;

    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(
        &mut self,
        event: Event<OpenRestore, OnRestore>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut out = Vec::new();
        if let Event::Opened(number, what) = &event {
            self.stop(&mut out);
            self.page = Some(Opened {
                number: *number,
                computer: what.computer.clone(),
                link: None,
                reading: None,
                rules: Rules::default(),
                shown: None,
            });
        }
        if let Event::Closed(number) = &event
            && self
                .page
                .as_ref()
                .is_some_and(|page| page.number == *number)
        {
            self.stop(&mut out);
            self.page = None;
        }
        self.sync(facts, &mut out);
        let wants = match event {
            Event::Tapped(number, end) => self.tapped(number, end),
            event => self.page.as_mut().map_or_else(Vec::new, |page| {
                let want = match event {
                    Event::Input(number, OnRestore::SetDone { run, id, done })
                        if number == page.number =>
                    {
                        page.rules
                            .card()
                            .filter(|card| card.todo_run.as_ref() == Some(&run))
                            .and_then(|card| {
                                card.todo
                                    .into_iter()
                                    .filter_map(|row| row.key)
                                    .find(|key| key.id() == id)
                            })
                            .and_then(|key| page.rules.tick(key, done))
                    }
                    Event::Answered(number, result)
                        if let Some(&Request::Read(local)) = self.numbers.get(number) =>
                    {
                        self.numbers.take(number);
                        page.reading = None;
                        page.rules
                            .answered(local, result.as_deref().ok(), now.steady)
                    }
                    Event::Frame(number, bytes)
                        if let Some(&Request::Watch(local)) = self.numbers.get(number) =>
                    {
                        page.rules.frame(local, &bytes);
                        None
                    }
                    Event::WatchEnded(number, _)
                        if let Some(&Request::Watch(local)) = self.numbers.get(number) =>
                    {
                        self.numbers.take(number);
                        page.reading = None;
                        page.rules.watch_ended(local, now.steady);
                        None
                    }
                    Event::Wakes => page.rules.wake(now.steady),
                    _ => None,
                };
                want.into_iter().collect()
            }),
        };
        self.orders(wants, &mut out);
        self.show(facts, &mut out);
        out
    }

    fn may_dispatch(&self, number: Number) -> bool {
        let Some(Request::Tap(opened, computer, tick)) = self.numbers.get(number) else {
            return false;
        };
        self.page.as_ref().is_some_and(|page| {
            page.number == *opened && page.computer == *computer && page.rules.may_dispatch(*tick)
        })
    }

    fn wake_at(&self) -> Option<Millis> {
        self.page.as_ref()?.rules.wake_at()
    }
}

impl Restore {
    fn tapped(&mut self, number: Number, end: TapEnd) -> Vec<Wants> {
        let Some(Request::Tap(opened, computer, tick)) = self.numbers.take(number) else {
            return Vec::new();
        };
        let Some(page) = &mut self.page else {
            return Vec::new();
        };
        if page.number == opened {
            let end = match end {
                TapEnd::Done(_) => End::Done,
                TapEnd::NotSent | TapEnd::NotStored { .. } => End::NotSent,
                TapEnd::MayHaveRun => End::MayHaveRun,
                TapEnd::Refused { code, .. }
                    if matches!(code.as_str(), "todo_not_found" | "run_unknown") =>
                {
                    End::Stale
                }
                TapEnd::Refused { detail, .. } => {
                    End::Refused(detail.as_deref().and_then(Causes::of_detail))
                }
            };
            page.rules.tapped(tick, end)
        } else if page.computer == computer {
            page.rules.reread()
        } else {
            Vec::new()
        }
    }
}
