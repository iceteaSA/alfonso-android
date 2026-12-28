//! A person with a phone, and two computers over a bad network. The taps go through `phone-changes`, as they do in the app. The
//! world knows what has really happened, and looks after each step whether the page has kept its promises.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_changes::{
    Action, Answer, ApplyPlan, Changes, ClearDnd, Command, CommandId, ComputerId, EarlierMove,
    Found, Given, LookId, Outcome, Runs, SetDnd, StartMove, StopMove, Whom, Why, WhyNot,
};
use phone_setup::{
    Came, ComputerKey, End, Event, Fonso, Front, Millis, ModelList, MoveSheet, MoveState, Now,
    Order, Page, Place, PlanNews, PlanSheet, Quiet, QuietKind, ReadId, Refusal, Setup, Standing,
    StartState, StopNews, Tap, TapId, Trouble, Until, WatchId, When,
};
use serde_json::{Value, json};

use crate::server::{HARNESSES, Server};
use crate::support::{FAY, MINUTE, REAL, Random, SECOND, row};

/// Another Fonso, on the first computer, whose page is opened now and then.
const UMA: &str = "ag_uma";
const NAMES: [&str; 2] = ["studio", "attic"];

/// What becomes of a send.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fate {
    Good,
    /// It's done, and the answer is lost.
    AnswerLost,
    /// It never arrives, and nobody knows that.
    Lost,
    /// Nobody knows what became of it, and it's done after that.
    DoneLate,
    /// It surely didn't run.
    DidNotRun,
    /// It's done, and the answer can't be read.
    Nonsense,
}

const FATES: [Fate; 9] = [
    Fate::Good,
    Fate::Good,
    Fate::Good,
    Fate::AnswerLost,
    Fate::Lost,
    Fate::DoneLate,
    Fate::DidNotRun,
    Fate::DidNotRun,
    Fate::Nonsense,
];

#[derive(Debug)]
enum Flight {
    /// A computer answers a reading. It says what is true at this moment, and the phone hears it later.
    Serve(ReadId, usize, &'static str, Value),
    Read(ReadId, Came),
    Notice(WatchId, Vec<u8>),
    WatchEnd(WatchId),
    List(Arc<[Fonso]>),
    Do(usize),
    SendEnd(usize, Option<Outcome>),
    Look(LookId, usize, phone_changes::Call),
    Looked(LookId, Option<Answer>),
    Where(CommandId),
    Models(ReadId),
}

struct Sent {
    change: phone_changes::ChangeId,
    command: CommandId,
    computer: usize,
    call: phone_changes::Call,
    answer: Option<Answer>,
}

struct Tapped {
    id: TapId,
    tap: Tap,
    computer: usize,
    /// How often a computer has done it.
    ran: usize,
    has_ended: bool,
}

pub struct World {
    pub now: Millis,
    pub random: Random,
    setup: Setup,
    changes: Changes,
    pub servers: [Server; 2],
    is_up: [bool; 2],
    offers_watches: [bool; 2],
    is_good: bool,
    flights: Vec<(Millis, u64, Flight)>,
    counter: u64,
    /// The open watches with their computers.
    watches: Vec<(WatchId, usize)>,
    /// Notices and lists come in their order.
    last_notice: Millis,
    last_list: Millis,
    sent: Vec<Sent>,
    taps: BTreeMap<CommandId, Tapped>,
    front: Option<Front>,
    /// What the person has before their eyes. It can be a moment behind.
    screen: Option<Page>,
    /// The plans that were on the screen: the computer, the number and what stood there.
    plans_shown: BTreeSet<(ComputerKey, u64, String)>,
    /// The questions whose notice was reported as shown, with its words.
    notices_shown: BTreeMap<phone_setup::QuestionId, String>,
    /// The question that the person has just said yes to, and its notice.
    confirmed: Option<(phone_setup::QuestionId, Option<String>)>,
    pub log: Vec<String>,
    pub seen: BTreeSet<&'static str>,
}

fn at(steady: Millis) -> (Now, phone_changes::Now) {
    let real = REAL + steady;
    (
        Now { steady, real },
        phone_changes::Now {
            steady,
            real,
            lasting: real,
        },
    )
}

fn key(computer: usize) -> ComputerKey {
    NAMES[computer].into()
}

fn id(computer: usize) -> ComputerId {
    ComputerId(computer as u32 + 1)
}

fn place_of(computer: &ComputerKey) -> usize {
    usize::from(computer.as_str() == NAMES[1])
}

impl World {
    pub fn new(seed: u64) -> Self {
        let (changes, _) = Changes::start(Found::default(), at(0).1);
        let mut world = Self {
            now: 0,
            random: Random::new(seed),
            setup: Setup::new(),
            changes,
            servers: [Server::new(NAMES[0], true), Server::new(NAMES[1], false)],
            is_up: [false; 2],
            offers_watches: [true; 2],
            is_good: false,
            flights: Vec::new(),
            counter: 0,
            watches: Vec::new(),
            last_notice: 0,
            last_list: 0,
            sent: Vec::new(),
            taps: BTreeMap::new(),
            front: None,
            screen: None,
            plans_shown: BTreeSet::new(),
            notices_shown: BTreeMap::new(),
            confirmed: None,
            log: Vec::new(),
            seen: BTreeSet::new(),
        };
        world.servers[0].remember();
        world.up(0);
        world.up(1);
        world.tells_the_list();
        world
    }

    pub fn story(&self) -> String {
        self.log.join("\n")
    }

    fn fly(&mut self, after: Millis, flight: Flight) {
        self.counter += 1;
        self.flights.push((self.now + after, self.counter, flight));
    }

    // The two halves of the app

    fn tell(&mut self, event: Event) {
        self.log.push(format!("{} {event:?}", self.now));
        for order in self.setup.handle(event, at(self.now).0) {
            self.log.push(format!("{}     {order:?}", self.now));
            self.does(order);
        }
        self.check();
        if self.random.once_in(3) {
            return;
        }
        self.looks();
    }

    /// The person sees the page as it is now.
    fn looks(&mut self) {
        self.screen = self.setup.page();
        let Some(page) = &self.screen else {
            return;
        };
        let Some(computer) = page.computer.clone() else {
            return;
        };
        if let Some(PlanSheet::Waits(plan)) = &page.setup.plan_sheet
            && let Some(generation) = plan.generation
        {
            let words = plan.changes.tools[0].name.to_string();
            self.plans_shown.insert((computer, generation, words));
        }
    }

    fn tell_changes(&mut self, event: phone_changes::Event) {
        self.log.push(format!("{} -- {event:?}", self.now));
        for action in self.changes.handle(event, at(self.now).1) {
            self.log.push(format!("{}     -- {action:?}", self.now));
            self.acts(action);
        }
    }

    fn does(&mut self, order: Order) {
        match order {
            Order::Read {
                id,
                computer,
                call,
                time,
            } => {
                assert!(self.front.is_some(), "nobody looks: {}", self.story());
                let computer = place_of(&computer);
                assert!(self.is_up[computer], "there's no session: {}", self.story());
                let params = serde_json::from_str(&call.params).expect("it's JSON");
                let after = self.random.between(0, 2 * SECOND);
                let is_lost = !self.is_good && self.random.once_in(12);
                if is_lost {
                    return self.fly(time.min(after), Flight::Read(id, Came::Nothing));
                }
                if !self.is_good && self.random.once_in(40) {
                    // The driver never says anything. The page has to end the wait by itself.
                    return;
                }
                self.fly(after, Flight::Serve(id, computer, call.operation, params));
            }
            Order::Forget(id) => {
                self.flights.retain(|(_, _, flight)| match flight {
                    Flight::Serve(its, ..) | Flight::Read(its, _) => *its != id,
                    _ => true,
                });
            }
            Order::Watch { id, computer, .. } => {
                assert!(self.front.is_some(), "nobody looks: {}", self.story());
                let computer = place_of(&computer);
                assert!(self.offers_watches[computer]);
                assert!(self.watches.is_empty(), "two watches: {}", self.story());
                self.watches.push((id, computer));
                self.notifies(id, computer);
            }
            Order::EndWatch(id) => self.watches.retain(|(its, _)| *its != id),
            Order::ReadModels { id, .. } => {
                assert!(self.front.is_some(), "nobody looks: {}", self.story());
                let after = self.random.between(0, SECOND);
                self.fly(after, Flight::Models(id));
            }
            Order::Tap { id, computer, tap } => self.sends(id, place_of(&computer), tap),
            Order::Unreadable(operation, why) => {
                panic!("{operation}: {why}: {}", self.story())
            }
        }
    }

    /// What the app will have to do with a tap of this page.
    fn sends(&mut self, tap_id: TapId, computer: usize, tap: Tap) {
        if let Tap::ApplyPlan { generation, .. } = &tap {
            let is_shown = |(its, number, _): &(ComputerKey, u64, String)| {
                (its, number) == (&key(computer), generation)
            };
            assert!(self.plans_shown.iter().any(is_shown), "{}", self.story());
        }
        if let Tap::StartMove {
            notice_shown,
            before,
            ..
        } = &tap
        {
            // A yes to a question, or "Try again", which claims nothing.
            let notice = match self.confirmed.take() {
                Some((question, notice)) => {
                    assert_eq!(self.notices_shown.get(&question), notice.as_ref());
                    notice
                }
                None => {
                    assert!(before.as_ref().is_some_and(|(_, is_stuck)| *is_stuck));
                    None
                }
            };
            assert_eq!(*notice_shown, notice.is_some(), "{}", self.story());
        }
        let command = CommandId(self.taps.len() as u64 + 1);
        let its = match tap.clone() {
            Tap::ApplyPlan {
                fonso,
                generation,
                when,
            } => phone_changes::Tap::ApplyPlan(ApplyPlan {
                fonso: fonso.to_string(),
                generation,
                when: match when {
                    When::Now => phone_changes::When::Now,
                    When::NextReduction => phone_changes::When::NextReduction,
                },
            }),
            Tap::StartMove {
                fonso,
                harness,
                model,
                notice_shown,
                before,
            } => phone_changes::Tap::StartMove(StartMove {
                fonso: fonso.to_string(),
                harness: harness.to_string(),
                model: phone_changes::Model {
                    provider: model.provider.to_string(),
                    model: model.model.to_string(),
                    variant: model.variant.map(|variant| variant.to_string()),
                },
                notice_shown,
                before: before.map(|(switch, is_stuck)| EarlierMove {
                    switch: switch.to_string(),
                    is_stuck,
                }),
            }),
            Tap::StopMove { fonso, switch } => phone_changes::Tap::StopMove(StopMove {
                fonso: fonso.to_string(),
                switch: switch.to_string(),
            }),
            Tap::Quieten { fonso, kind, until } => phone_changes::Tap::SetDnd(SetDnd {
                whom: whom(&fonso, kind),
                until,
            }),
            Tap::EndQuiet { fonso, kind } => phone_changes::Tap::ClearDnd(ClearDnd {
                whom: whom(&fonso, kind),
            }),
        };
        let tapped = Tapped {
            id: tap_id,
            tap,
            computer,
            ran: 0,
            has_ended: false,
        };
        self.taps.insert(command, tapped);
        self.tell_changes(phone_changes::Event::Tap(Command {
            id: command,
            computer: id(computer),
            given: Given::First,
            tap: its,
            until: None,
        }));
    }

    fn acts(&mut self, action: Action) {
        match action {
            Action::StoreLine { id, .. } => {
                self.tell_changes(phone_changes::Event::LineStored(id));
            }
            Action::Send {
                change,
                command,
                computer,
                call,
                time,
                ..
            } => {
                let command = command.expect("only taps are sent here");
                let computer = computer.0 as usize - 1;
                let send = self.sent.len();
                self.sent.push(Sent {
                    change,
                    command,
                    computer,
                    call,
                    answer: None,
                });
                let fate = match (self.is_up[computer], self.is_good) {
                    (false, _) => Fate::DidNotRun,
                    (true, true) => Fate::Good,
                    (true, false) => self.random.one_of(&FATES),
                };
                self.log.push(format!("{}         {fate:?}", self.now));
                let soon = self.random.between(0, 3 * SECOND);
                let way = self.random.between(0, SECOND);
                match fate {
                    Fate::Good => {
                        self.fly(soon, Flight::Do(send));
                        self.fly(soon + way, Flight::SendEnd(send, None));
                    }
                    Fate::AnswerLost => {
                        self.fly(soon, Flight::Do(send));
                        let late = soon + self.random.between(0, time);
                        self.fly(late, Flight::SendEnd(send, Some(Outcome::Unknown)));
                    }
                    Fate::Lost => self.fly(time, Flight::SendEnd(send, Some(Outcome::Unknown))),
                    Fate::DoneLate => {
                        self.fly(soon, Flight::SendEnd(send, Some(Outcome::Unknown)));
                        let late = soon + self.random.between(0, 40 * SECOND);
                        self.fly(late, Flight::Do(send));
                    }
                    Fate::DidNotRun => {
                        let outcome = Outcome::DidNotRun(WhyNot::NotReady);
                        self.fly(soon, Flight::SendEnd(send, Some(outcome)));
                    }
                    Fate::Nonsense => {
                        self.fly(soon, Flight::Do(send));
                        let outcome = Outcome::Ran(Answer::Body(b"[1]".to_vec()));
                        self.fly(soon + way, Flight::SendEnd(send, Some(outcome)));
                    }
                }
            }
            Action::Look {
                look,
                computer,
                call,
                ..
            } => {
                let after = self.random.between(0, SECOND);
                let computer = computer.0 as usize - 1;
                if !self.is_good && self.random.once_in(5) {
                    return self.fly(after, Flight::Looked(look, None));
                }
                self.fly(after, Flight::Look(look, computer, call));
            }
            Action::ForgetLook(look) => self.flights.retain(|(_, _, flight)| match flight {
                Flight::Look(its, ..) | Flight::Looked(its, _) => *its != look,
                _ => true,
            }),
            Action::WhereIs(command) => {
                let after = self.random.between(0, 2 * SECOND);
                self.fly(after, Flight::Where(command));
            }
            Action::Reply(reply) => self.replies(reply.id, reply.end),
            Action::EndLine(..) | Action::Progress(..) | Action::Goes { .. } => {}
            action => panic!("nobody has asked for {action:?}"),
        }
    }

    fn replies(&mut self, command: CommandId, end: phone_changes::End) {
        use phone_changes::{Done, End as Ended};
        let tapped = self.taps.get_mut(&command).expect("somebody has tapped");
        assert!(!tapped.has_ended, "it has two ends");
        tapped.has_ended = true;
        let (id, ran) = (tapped.id, tapped.ran);
        let end = match end {
            Ended::Done(Done::Moves { switch }) => End::Done {
                switch: Some(switch.into()),
            },
            Ended::Done(_) => End::Done { switch: None },
            Ended::Refused(refused) => End::Refused(match refused.why {
                Why::Moving | Why::MovedAway => Refusal::FonsoMoves,
                Why::Code(code) => Refusal::Code {
                    code: code.into(),
                    reasons: None,
                },
                _ => Refusal::Storage,
            }),
            Ended::NotSent | Ended::Restoring | Ended::TakenBack => End::NotSent,
            Ended::MaybeArrived { .. } => End::NotKnown,
        };
        let is_once = matches!(tapped.tap, Tap::ApplyPlan { .. } | Tap::StartMove { .. });
        if is_once && matches!(end, End::Refused(_) | End::NotSent) {
            assert_eq!(ran, 0, "{}", self.story());
        }
        self.tell(Event::Ended(id, end));
    }

    // The computers

    fn up(&mut self, computer: usize) {
        self.session_ends(computer);
        self.is_up[computer] = true;
        self.tell_changes(phone_changes::Event::SessionUp(id(computer)));
        self.offers_watches[computer] = self.is_good || !self.random.once_in(3);
        let lacks = match self.offers_watches[computer] {
            true => vec![],
            false => vec!["agent.switch_status_watch".to_owned()],
        };
        self.tell(Event::Computer(key(computer), Standing::Here { lacks }));
    }

    fn down(&mut self, computer: usize) {
        if self.is_up[computer] {
            self.session_ends(computer);
            self.is_up[computer] = false;
            self.tell_changes(phone_changes::Event::SessionDown(id(computer)));
            self.tell(Event::Computer(key(computer), Standing::Away));
        }
    }

    /// Everything of this session that is on its way is lost, but a send goes on.
    fn session_ends(&mut self, computer: usize) {
        let gone: Vec<WatchId> = (self.watches.iter())
            .filter(|(_, its)| *its == computer)
            .map(|(id, _)| *id)
            .collect();
        self.watches.retain(|(_, its)| *its != computer);
        self.flights.retain(|(_, _, flight)| match flight {
            Flight::Serve(_, its, ..) | Flight::Look(_, its, _) => *its != computer,
            Flight::Notice(id, _) | Flight::WatchEnd(id) => !gone.contains(id),
            _ => true,
        });
    }

    fn home(&self) -> Option<usize> {
        self.servers
            .iter()
            .position(|server| server.has_fay && !server.is_leaving)
    }

    /// The list of Fonsos as the computers have it now. It comes a moment later, and never before an older one.
    fn tells_the_list(&mut self) {
        let home = self
            .servers
            .iter()
            .find(|server| server.has_fay)
            .expect("one has her");
        let uma = json!({"agentId": UMA, "activity": "idle",
            "project": {"id": "p", "name": "Harbour walk"}, "supervisorAgentId": FAY});
        let list = [
            Fonso {
                id: FAY.into(),
                name: Some("Fay".into()),
                on: self.home().map(key),
                row: Some(row(FAY, &home.row())),
                is_leaving: false,
            },
            Fonso {
                id: UMA.into(),
                name: Some("Uma".into()),
                on: Some(key(0)),
                row: Some(row(UMA, &uma)),
                is_leaving: false,
            },
        ];
        let due = (self.now + self.random.between(0, 3 * SECOND)).max(self.last_list);
        self.last_list = due;
        self.fly(due - self.now, Flight::List(list.into()));
    }

    fn notifies(&mut self, watch: WatchId, computer: usize) {
        let params = json!({ "agentId": FAY });
        let (answer, _) = self.servers[computer].serve("agent.switch_status", &params);
        let due = (self.now + self.random.between(0, SECOND)).max(self.last_notice);
        self.last_notice = due;
        let flight = match answer {
            Answer::Body(body) => Flight::Notice(watch, body),
            // The Fonso isn't here any more.
            Answer::Refused { .. } => Flight::WatchEnd(watch),
        };
        self.fly(due - self.now, flight);
    }

    fn has_changed(&mut self, computer: usize) {
        self.servers[computer].remember();
        self.tells_the_list();
        for (watch, its) in self.watches.clone() {
            if its == computer {
                self.notifies(watch, computer);
            }
        }
    }

    /// Something happens on a computer, by itself or by somebody on another device.
    pub fn something_happens(&mut self) {
        let Some(home) = self.home() else {
            // Her move to the other computer ends, or is given up.
            let from = self
                .servers
                .iter()
                .position(|its| its.has_fay)
                .expect("one has her");
            let [one, other] = &mut self.servers;
            if self.random.once_in(3) {
                self.servers[from].is_leaving = false;
            } else if from == 0 {
                one.hands_over(other);
            } else {
                other.hands_over(one);
            }
            return self.tells_the_list();
        };
        let (what, chance) = (self.random.below(24), self.random.once_in(2));
        let harness = self.random.one_of(&HARNESSES);
        let step = self.random.below(5);
        let number = self.counter;
        let server = &mut self.servers[home];
        match what {
            0..4 => server.another_plan(chance),
            4 => server.plan = None, // It's withdrawn, and nobody has applied it.
            5 => server.plan_is_applied(),
            6 => {
                if let Some(plan) = &mut server.plan
                    && step > 1
                {
                    // What a runner can do is another thing after its update.
                    plan.can_wait = !plan.can_wait;
                } else if let Some(plan) = &mut server.plan {
                    plan.mode = if chance { "now" } else { "next_run" };
                }
            }
            7..15 => server.move_goes_on(step),
            15 => {
                // Another device starts one, or stops one.
                let words = json!({"agentId": FAY, "harness": harness, "noticeShown": true,
                    "model": {"provider": "anthropic", "model": "another"}});
                server.serve("agent.switch_harness", &words);
            }
            16 => {
                let id = server.switch.as_ref().map(|switch| switch.id.clone());
                let words = json!({"switchId": id.unwrap_or_default()});
                server.serve("agent.switch_harness_cancel", &words);
            }
            17 | 18 => {
                let notice = chance.then(|| format!("Notice {number} for {harness}."));
                server.notices.insert(harness, notice);
            }
            19 => {
                if !server.closed.remove(harness) {
                    server.closed.insert(harness);
                }
            }
            20 => server.quiet = if chance { None } else { Some(Some(REAL)) },
            21 => (server.asleep, server.is_restarting) = (None, chance),
            22 => server.all_quiet = chance,
            _ => {
                // Nobody moves to another computer in the middle of a move to another harness.
                if server
                    .switch
                    .as_ref()
                    .is_none_or(|switch| !switch.is_open())
                {
                    server.is_leaving = true;
                }
            }
        }
        self.has_changed(home);
    }

    pub fn network(&mut self) {
        let computer = self.random.below(2);
        match self.random.below(4) {
            0 => self.down(computer),
            1 | 2 => self.up(computer),
            _ => {
                if let Some((watch, _)) = self.watches.pop() {
                    self.fly(0, Flight::WatchEnd(watch));
                }
            }
        }
    }

    // The person

    pub fn person(&mut self) {
        if self.random.once_in(8) || self.front.is_none() {
            let place = self.random.one_of(&[
                Place::Setup,
                Place::Setup,
                Place::Setup,
                Place::Team,
                Place::Chat,
                Place::Context,
                Place::Panel,
            ]);
            let id = if self.random.once_in(8) { UMA } else { FAY };
            let front = Front {
                fonso: id.into(),
                place,
            };
            let front = (!self.random.once_in(5)).then_some(front);
            self.front.clone_from(&front);
            self.screen = None;
            return self.tell(Event::Front(front));
        }
        let Some(page) = self
            .screen
            .clone()
            .filter(|page| page.fonso.as_str() == FAY)
        else {
            return;
        };
        if let Some(event) = self.taps(&page) {
            self.tell(event);
            self.confirmed = None;
        }
    }

    /// Something that a person can do with what is on the screen.
    fn taps(&mut self, page: &Page) -> Option<Event> {
        let setup = &page.setup;
        let what = self.random.below(12);
        Some(match what {
            0 => Event::ReadAnew,
            1 | 2 if setup.plan_sheet.is_none() => Event::OpenPlan,
            1..5 => match &setup.plan_sheet {
                Some(PlanSheet::Waits(plan)) if plan.can_tap => Event::Apply {
                    generation: plan.generation.expect("it can be tapped"),
                    when: self.random.one_of(plan.buttons).when(),
                },
                _ => return None,
            },
            5 => {
                if self.random.once_in(4) {
                    Event::ClosePlan
                } else {
                    Event::CloseMove
                }
            }
            6..10 => return self.moves(page),
            10 => {
                let kind = self
                    .random
                    .one_of(&[QuietKind::DoNotDisturb, QuietKind::Sleep]);
                Event::EndQuiet(kind)
            }
            _ => {
                let kind = self
                    .random
                    .one_of(&[QuietKind::DoNotDisturb, QuietKind::Sleep]);
                Event::Quieten(kind, self.random.one_of(&[Until::OneHour, Until::IEndIt]))
            }
        })
    }

    fn moves(&mut self, page: &Page) -> Option<Event> {
        let setup = &page.setup;
        match &setup.move_sheet {
            None => {}
            Some(MoveSheet::Harnesses { targets }) => {
                let target = &targets.get(self.random.below(targets.len().max(1)))?;
                return Some(Event::ChooseHarness(target.harness.id.clone()));
            }
            Some(MoveSheet::Models {
                models: Some(ModelList::Models { models }),
                ..
            }) => {
                return Some(Event::ChooseModel(models[0].clone()));
            }
            Some(MoveSheet::Models { .. }) => return Some(Event::BackInMove),
            Some(MoveSheet::Question(question)) => {
                if question.can_confirm || self.random.once_in(6) {
                    let notice = question.notice.as_ref().map(ToString::to_string);
                    self.confirmed = Some((question.id, notice));
                    return Some(Event::Confirm(question.id));
                }
                let notice = question.notice.as_ref()?;
                self.notices_shown.insert(question.id, notice.to_string());
                return Some(Event::NoticeShown(question.id));
            }
        }
        if let Some(card) = &setup.card {
            if card.can_try_again {
                return Some(Event::TryAgain(card.switch.clone()));
            }
            if card.can_stop && self.random.once_in(3) {
                return Some(Event::StopMove(card.switch.clone()));
            }
        }
        setup.can_move.then_some(Event::OpenMove)
    }

    // What happens by itself

    fn land(&mut self, flight: Flight) {
        match flight {
            Flight::Serve(id, computer, operation, params) => {
                let (answer, _) = self.servers[computer].serve(operation, &params);
                let came = match answer {
                    Answer::Body(body) => Came::Answer(body),
                    Answer::Refused { .. } => Came::Nothing,
                };
                let after = self.random.between(0, 2 * SECOND);
                self.fly(after, Flight::Read(id, came));
            }
            Flight::Read(id, came) => self.tell(Event::Read(id, came)),
            Flight::Notice(watch, body) => self.tell(Event::Notice(watch, body)),
            Flight::WatchEnd(watch) => {
                self.watches.retain(|(its, _)| *its != watch);
                self.tell(Event::WatchEnded(watch));
            }
            Flight::List(list) => self.tell(Event::Fonsos(list)),
            Flight::Do(send) => self.is_done(send),
            Flight::SendEnd(send, outcome) => {
                let sent = &self.sent[send];
                let outcome = outcome.unwrap_or_else(|| {
                    Outcome::Ran(sent.answer.clone().expect("it's done before it's answered"))
                });
                self.tell_changes(phone_changes::Event::Ended(sent.change, outcome));
            }
            Flight::Look(look, computer, call) => {
                let (answer, _) = self.servers[computer].call(&call);
                self.fly(0, Flight::Looked(look, Some(answer)));
            }
            Flight::Looked(look, answer) => {
                self.tell_changes(phone_changes::Event::Looked(look, answer));
            }
            Flight::Where(command) => {
                let runs = match self.home() {
                    Some(home) => Runs::On {
                        computer: id(home),
                        moves: None,
                    },
                    None => Runs::Moving,
                };
                self.tell_changes(phone_changes::Event::Runs(command, runs));
            }
            Flight::Models(id) => {
                let model = phone_setup::Model {
                    provider: "anthropic".into(),
                    model: "claude".into(),
                    variant: None,
                    service_tier: None,
                };
                let list = match !self.is_good && self.random.once_in(6) {
                    true => ModelList::Failed,
                    false => ModelList::Models {
                        models: [model].into(),
                    },
                };
                self.tell(Event::Models(id, list));
            }
        }
    }

    /// A send arrives, and its computer does what it says. **This is where the test finds a plan that is applied without having
    /// been on the screen, and a plan or a move that goes out twice.**
    fn is_done(&mut self, send: usize) {
        let sent = &self.sent[send];
        let (computer, command) = (sent.computer, sent.command);
        let params: Value = serde_json::from_str(&sent.call.params).expect("it's JSON");
        let before = self.servers[computer].plan.clone();
        let (answer, has_changed) = self.servers[computer].call(&self.sent[send].call.clone());
        self.sent[send].answer = Some(answer);
        self.log
            .push(format!("{}         done: {has_changed}", self.now));
        if !has_changed {
            return;
        }
        let tapped = self.taps.get_mut(&command).expect("somebody has tapped");
        tapped.ran += 1;
        let (ran, was_for) = (tapped.ran, tapped.computer);
        match tapped.tap.clone() {
            Tap::ApplyPlan { generation, .. } => {
                assert_eq!(ran, 1, "applied twice: {}", self.story());
                assert_eq!(was_for, computer, "{}", self.story());
                let plan = before.expect("something was applied");
                let shown = (key(computer), generation, plan.words);
                assert!(
                    self.plans_shown.contains(&shown),
                    "never on the screen: {}",
                    self.story()
                );
                self.seen.insert("a plan is applied");
            }
            Tap::StartMove { .. } => {
                assert_eq!(ran, 1, "started twice: {}", self.story());
                assert_eq!(was_for, computer, "{}", self.story());
                self.seen.insert(match params["noticeShown"] == true {
                    true => "a move with a notice",
                    false => "a move without a notice",
                });
            }
            Tap::StopMove { .. } => {
                self.seen.insert("a stop");
            }
            Tap::Quieten { .. } | Tap::EndQuiet { .. } => {}
        }
        self.has_changed(computer);
    }

    /// Lets the time go on.
    pub fn run(&mut self, span: Millis) {
        let end = self.now + span;
        loop {
            let first = (self.flights.iter().enumerate())
                .min_by_key(|(_, (due, number, _))| (*due, *number))
                .map(|(place, (due, ..))| (*due, place));
            let wakes = [self.setup.wake_at(), self.changes.wake_at()];
            let wake = wakes.into_iter().flatten().min();
            match first {
                Some((due, place)) if due <= end && wake.is_none_or(|at| due <= at) => {
                    let (.., flight) = self.flights.remove(place);
                    self.now = self.now.max(due);
                    self.land(flight);
                    continue;
                }
                _ => {}
            }
            match wake {
                Some(at) if at <= end => {
                    self.now = self.now.max(at);
                    if wakes[0].is_some_and(|at| at <= self.now) {
                        self.tell(Event::Tick);
                        let wake = self.setup.wake_at();
                        assert!(
                            wake.is_none_or(|at| at > self.now),
                            "it stands still: {}",
                            self.story()
                        );
                    }
                    if wakes[1].is_some_and(|at| at <= self.now) {
                        self.tell_changes(phone_changes::Event::Tick);
                    }
                }
                _ => break,
            }
        }
        self.now = end;
    }

    // The promises

    /// Every word on the page about an end has to have been true at its computer.
    fn check(&mut self) {
        let Some(page) = self.setup.page() else {
            assert_eq!(self.front, None);
            assert_eq!(self.setup.wake_at(), None, "{}", self.story());
            return;
        };
        let front = self.front.as_ref().expect("a page is in front");
        assert_eq!(page.fonso, front.fonso);
        if page.fonso.as_str() != FAY {
            return;
        }
        let server = page
            .computer
            .as_ref()
            .map(|its| &self.servers[place_of(its)]);
        if let Some(card) = &page.setup.card {
            let was = |state: &'static str| {
                (self.servers.iter())
                    .any(|its| its.states.contains(&(card.switch.to_string(), state)))
            };
            let (word, is_true) = match card.state {
                MoveState::Moves | MoveState::GoesBack => ("it moves", was("running")),
                MoveState::Stuck { .. } => ("it's stuck", was("stuck")),
                MoveState::Done => ("it's done", was("done")),
                MoveState::Stopped { .. } => ("it has stopped", was("aborted")),
            };
            assert!(is_true, "{word}? {}", self.story());
            self.seen.insert(word);
            match &card.stop_news {
                Some(StopNews::TooLate) => {
                    // While Fay is on her way to another computer, the page still shows what the old one has said.
                    let is_past = |its: &Server| its.past_the_point.contains(&*card.switch);
                    let is_true = self.servers.iter().any(is_past);
                    assert!(is_true, "{}", self.story());
                    self.seen.insert("too late");
                }
                Some(StopNews::Trouble(Trouble::NotKnown)) => {
                    self.seen.insert("a stop that nobody knows of");
                }
                _ => {}
            }
        }
        match page.setup.start.map(|start| start.state) {
            Some(StartState::Trouble(Trouble::NotKnown)) => {
                self.seen.insert("a start that nobody knows of");
            }
            Some(StartState::Trouble(Trouble::Refused(_))) => {
                self.seen.insert("a refused start");
            }
            Some(StartState::Trouble(Trouble::NotSent)) => {
                self.seen.insert("a start that never left");
            }
            _ => {}
        }
        match &page.setup.plan_sheet {
            Some(PlanSheet::Latest | PlanSheet::NothingWaits) => {
                let is_true = server.is_none_or(|its| its.was_without_a_plan);
                assert!(is_true, "{}", self.story());
                let word = match page.setup.plan_sheet {
                    Some(PlanSheet::NothingWaits) => "nothing waits",
                    _ => "the latest plan",
                };
                self.seen.insert(word);
            }
            Some(PlanSheet::Waits(plan)) => {
                let words = &*plan.changes.tools[0].name;
                let generation = plan.generation.expect("each has a number");
                let its = server.and_then(|its| its.plans.get(&generation));
                assert!(
                    server.is_none() || its.is_some_and(|its| its == words),
                    "{}",
                    self.story()
                );
                match &plan.news {
                    Some(PlanNews::Replaced) => {
                        self.seen.insert("another plan has taken its place");
                    }
                    Some(PlanNews::CannotWaitNow) => {
                        self.seen.insert("it can't wait now");
                    }
                    Some(PlanNews::Trouble(_)) => {
                        self.seen.insert("a plan that wasn't applied");
                    }
                    None => {}
                }
            }
            _ => {}
        }
    }

    /// Everything works again, and nothing happens any more. Then the page says what is true.
    pub fn comes_to_rest(&mut self) {
        self.is_good = true;
        if self.home().is_none() {
            for server in &mut self.servers {
                server.is_leaving = false;
            }
        }
        self.up(0);
        self.up(1);
        self.run(5 * MINUTE);
        let open: Vec<_> = self
            .taps
            .values()
            .filter(|tap| !tap.has_ended)
            .map(|tap| &tap.tap)
            .collect();
        assert!(open.is_empty(), "{open:?} has no end: {}", self.story());
        self.tells_the_list();
        let front = Some(Front {
            fonso: FAY.into(),
            place: Place::Setup,
        });
        if self.front != front {
            self.front.clone_from(&front);
            self.tell(Event::Front(front));
        }
        self.run(MINUTE);
        self.tell(Event::OpenPlan);
        self.run(MINUTE);
        self.is_true();
        // A move that goes on is watched, and says nothing new. So nothing is read any more.
        let before = self.log.len();
        self.run(10 * MINUTE);
        assert_eq!(
            self.log.len(),
            before,
            "something happens at rest: {}",
            self.story()
        );
    }

    fn is_true(&self) {
        let page = self.setup.page().expect("a page is in front");
        let home = self.home().expect("she has arrived");
        let server = &self.servers[home];
        let story = || self.story();
        assert_eq!(page.computer, Some(key(home)));
        assert!(page.is_current, "{}", story());
        let setup = &page.setup;
        assert_eq!(
            setup.harness.as_ref().map(|its| &*its.id),
            Some(&*server.harness)
        );
        assert!(setup.model.is_some(), "{}", story());

        match (&setup.plan_sheet, &server.plan) {
            (Some(PlanSheet::Waits(shown)), Some(plan)) => {
                assert_eq!(shown.generation, Some(plan.generation), "{}", story());
                assert_eq!(&*shown.changes.tools[0].name, plan.words);
                assert_eq!((shown.tap, &shown.news), (None, &None), "{}", story());
                assert_eq!(shown.can_tap, !shown.buttons.is_empty(), "{}", story());
                let is_left = matches!(plan.mode, "free_points" | "next_view");
                assert_eq!(!shown.buttons.is_empty(), is_left);
                assert_eq!(setup.plan.is_some(), is_left, "{}", story());
            }
            (Some(PlanSheet::Latest), None) => assert_eq!(setup.plan, None),
            (sheet, plan) => panic!("{sheet:?} isn't {plan:?}: {}", story()),
        }

        let open = server.switch.as_ref().filter(|switch| switch.is_open());
        match (&setup.card, open) {
            (Some(card), Some(switch)) => {
                assert_eq!(*card.switch, *switch.id, "{}", story());
                let state = match switch.state {
                    "stuck" => MoveState::Stuck { says: None },
                    _ if switch.is_cancelled => MoveState::GoesBack,
                    _ => MoveState::Moves,
                };
                assert_eq!(card.state, state, "{}", story());
                assert_eq!(card.steps.len(), switch.steps + 1);
                assert_eq!(card.can_stop, switch.cancellable, "{}", story());
                assert_eq!(
                    (card.stop, card.can_try_again),
                    (None, switch.state == "stuck")
                );
            }
            (None, None) => {}
            (Some(card), None) => {
                let last = server.switch.as_ref().expect("there was one");
                assert_eq!(*card.switch, *last.id, "{}", story());
                let is_over = matches!(card.state, MoveState::Done | MoveState::Stopped { .. });
                assert!(is_over, "{:?}: {}", card.state, story());
            }
            (None, Some(switch)) => panic!("no card for {switch:?}: {}", story()),
        }
        let can_go =
            |harness: &&str| server.harness != **harness && !server.closed.contains(*harness);
        // From these two the row is there also when every harness says why it can't be chosen.
        let is_told = matches!(server.harness.as_str(), "opencode2" | "claude-code");
        let can_move = open.is_none() && (is_told || HARNESSES.iter().any(can_go));
        assert_eq!(setup.can_move, can_move, "{}", story());

        let asleep = match (server.asleep, server.is_restarting) {
            (Some(until), _) => Some(Quiet::ByPerson { until }),
            (None, true) => Some(Quiet::UntilRestart),
            (None, false) => None,
        };
        let quiet = match server.quiet {
            Some(until) => Some(Quiet::ByPerson { until }),
            None => server.all_quiet.then_some(Quiet::ForAll { until: None }),
        };
        let states = [setup.quiet[0].state, setup.quiet[1].state];
        assert_eq!(states, [quiet, asleep], "{}", story());
        assert!(setup.quiet.iter().all(|row| !row.is_sending));
    }
}

fn whom(fonso: &phone_setup::FonsoId, kind: QuietKind) -> Whom {
    match kind {
        QuietKind::DoNotDisturb => Whom::Fonso(fonso.to_string()),
        QuietKind::Sleep => Whom::Asleep(fonso.to_string()),
    }
}
