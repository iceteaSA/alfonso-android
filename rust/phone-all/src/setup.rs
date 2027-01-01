//! Joins [`phone_setup`] to the core: with whom a Fonso works, what it runs on, and the taps on its plan, its move to another program
//! and its rest.
//!
//! The rules live as long as the app, because a tap can outlive its page. **They know the page only while the person sees it.** When
//! something else lies over it, they let go of what they have asked for, and the screen keeps the last page that it has.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use phone_changes::{ApplyPlan, ClearDnd, EarlierMove, SetDnd, StartMove, StopMove, Whom};
use phone_feature::causes::{self, Reasons, Trouble, Wanted};
use phone_feature::{
    Call, Change, Computer, ComputerKey, ComputerName, Event, Face, Facts, Failure, Feature,
    FonsoId, Millis, Now, Number, Numbers, Offer, Order, PageNumber, Patience, PersonaDetails,
    Portrait, PortraitSize, Random, Session, Tap, TapEnd, Told, ToldKind, Whose,
};
use phone_setup::{
    ApplyButton, Came, End, Event as Its, Fonso, Front, Model, ModelList, MoveExplanation,
    MoveSheet, MoveState, OPERATIONS, Order as Does, Page, Place, QuestionId, QuietKind, ReadId,
    Refusal, Refused, ReportsTo, Setup as Rules, Standing, Tap as Wish, TapId, Team, Until,
    WatchId, When, Zone,
};
use phone_wire::OnAMove;
use phone_wire::services::PREFRONTAL;
use serde_json::Value;

use crate::faces::{FaceOf, faces_of};
use crate::models::{self, NameOfModel, Names};

type Orders = Vec<Order<OpenSetup, SetupPage>>;

/// The code with which a computer refuses to stop a move that can only go on.
const TOO_LATE: &str = "switch_not_cancellable";

/// What a number of ours stands for. The ids are the crate's own.
#[derive(Clone, Debug, PartialEq)]
enum Ordered {
    Reading(ReadId),
    Watch(WatchId),
    Models(ReadId),
    Names,
    Tap(TapId),
}

/// Opens the page behind the chat with a Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenSetup {
    /// Whose.
    pub fonso: FonsoId,
    /// Which tab. **[`Place::Chat`] is for the chat itself:** the screen opens this page beside it, unseen, and gets the card of a move.
    /// It never says that this one lies uppermost, and it closes it with the chat. **[`Place::Panel`] is for the panel beside the message
    /// field:** its page is made of this one and two others, one of which lies uppermost. It closes all three together.
    pub place: Place,
    /// The time zone of the phone, with its changes in the next two days. "Until 08:00" needs it.
    pub zone: Zone,
}

/// What the person does on the page, and what only the screen knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnSetup {
    /// They turn to another tab.
    Turn(Place),
    /// The phone's time zone is another one, or a day has passed and its next changes are others.
    Zone(Zone),
    /// "Try again", or they pull the page down.
    ReadAnew,
    /// They open the sheet "New plan".
    OpenPlan,
    /// They close it.
    ClosePlan,
    /// They tap one of its buttons.
    Apply {
        /// The number of the plan that was on the screen.
        generation: u64,
        /// The button.
        button: ApplyButton,
    },
    /// They open the sheet "Move to another harness…".
    OpenMove,
    /// They close it.
    CloseMove,
    /// They choose a harness.
    ChooseHarness {
        /// Its id.
        harness: Arc<str>,
    },
    /// They choose a model.
    ChooseModel(Model),
    /// They go one page back in the sheet.
    BackInMove,
    /// **The computer's notice was on the screen,** all of it, under this question. Without this word there's no yes to a move that has
    /// a notice.
    NoticeShown(QuestionId),
    /// They say yes to the move.
    Confirm(QuestionId),
    /// They tap "Try again" at a move that is stuck, named by its [`MoveCard::switch`](phone_setup::MoveCard::switch).
    TryAgain {
        /// Which move.
        switch: Arc<str>,
    },
    /// They tap "Stop the move".
    StopMove {
        /// Which move.
        switch: Arc<str>,
    },
    /// They turn on "Do not disturb" or "Sleep".
    Quieten(QuietKind, Until),
    /// They end one of the two.
    EndQuiet(QuietKind),
}

/// The page behind the chat.
#[derive(Clone, Debug, PartialEq)]
pub struct SetupPage {
    /// Which tab is chosen.
    pub place: Place,
    /// The Fonso's name.
    pub name: Option<Arc<str>>,
    /// Its picture in the head of the page.
    pub face: Face,
    /// What the person calls its computer.
    pub on: Option<Arc<ComputerName>>,
    /// The services of the computer are still starting. **So the screen shows the skeleton for what isn't there,** and never says that the
    /// computer is too old.
    pub is_starting: bool,
    /// The tabs. `None` until the page was seen for the first time, see [`OpenSetup::place`].
    pub its: Option<Arc<Page>>,
    /// The pictures of the Fonsos on the tab "Team", in the size of a row.
    pub faces: Arc<[FaceOf]>,
    /// What the models on the page are called. One that isn't in here is shown by its id.
    pub models: Arc<[NameOfModel]>,
    /// Why the selected program has no models to offer.
    pub models_trouble: Option<Box<Trouble>>,
    /// More about refused taps on the page, where it says only that they didn't work and the computer has said why.
    pub refused: Arc<[SetupRefused]>,
    /// Why the chat move on the Setup tab stopped, if there are words for its cause.
    pub stopped_explanation: Option<MoveExplanation>,
}

/// Why a tap was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupRefused {
    /// Which one.
    pub of: Refused,
    /// Why.
    pub trouble: Trouble,
}

/// The rules, and what they needn't know: numbers, the computers as the core has them, pictures, and which page is open.
#[derive(Debug, Default)]
pub struct Setup {
    rules: Rules,
    numbers: Numbers<Ordered>,
    /// Every question and watch that is open, with its computer.
    open: Vec<(Number, ComputerKey)>,
    page: Option<(PageNumber, OpenSetup)>,
    /// What the rules were told last: the computers with their session and what they lack, the Fonsos, and what is seen.
    told: BTreeMap<ComputerKey, (Session, Vec<String>)>,
    fonsos: Arc<[Fonso]>,
    front: Option<Front>,
    /// The newest page of the rules, also while they have none because nobody sees it.
    its: Option<Arc<Page>>,
    names: Names,
    /// Since when the names are waited for, and how long the next question for them may take.
    asked_at: Millis,
    /// For the models and for their names.
    patience: [Patience; 2],
    /// When each list of models was asked for.
    models_asked: BTreeMap<Number, ModelRead>,
    models_reasons: Option<(ComputerKey, Reasons)>,
    installations: models::Installations,
    portraits: Vec<Portrait>,
    shown: Option<SetupPage>,
    outbox_model_names: Arc<causes::outbox::ModelNames>,
    personas: Arc<[PersonaDetails]>,
}

#[derive(Debug)]
struct ModelRead {
    since: Millis,
    computer: ComputerKey,
    harness: Arc<str>,
    /// Outer `Some` while a program status request is outstanding, even if the empty model list came without a reason.
    status: Option<Option<phone_wire::WhyEmpty>>,
    reasons: Option<Reasons>,
}

/// The session, and which operations the computer lacks in it. `None` without a session, and as long as its services are starting: what
/// isn't there yet would count as not offered for the whole session.
fn standing_of(computer: &Computer) -> Option<(Session, Vec<String>)> {
    let session = computer.session?;
    let mut lacks = Vec::new();
    for operation in OPERATIONS {
        match computer.offers.of(PREFRONTAL, operation) {
            Offer::Yes => {}
            Offer::No => lacks.push(operation.to_owned()),
            Offer::NotKnownYet => return None,
        }
    }
    Some((session, lacks))
}

fn fonsos_of(facts: &Facts) -> Vec<Fonso> {
    let fonso = |its: &phone_feature::Fonso| Fonso {
        id: its.id.clone(),
        name: its.name.clone(),
        on: (its.on.and_then(|id| facts.computer(id))).map(|its| its.key.clone()),
        row: its.row.clone(),
        is_leaving: its.now.moves.is_some(),
    };
    facts.fonsos.iter().map(fonso).collect()
}

fn whom(fonso: &FonsoId, kind: QuietKind) -> Whom {
    match kind {
        QuietKind::DoNotDisturb => Whom::Fonso(fonso.to_string()),
        QuietKind::Sleep => Whom::Asleep(fonso.to_string()),
    }
}

/// The tap as `phone-changes` has it. That one knows how long each may take and what to do in a doubt.
fn known(wish: Wish) -> phone_changes::Tap {
    match wish {
        Wish::ApplyPlan {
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
        Wish::StartMove {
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
        Wish::StopMove { fonso, switch } => phone_changes::Tap::StopMove(StopMove {
            fonso: fonso.to_string(),
            switch: switch.to_string(),
        }),
        Wish::Quieten { fonso, kind, until } => phone_changes::Tap::SetDnd(SetDnd {
            whom: whom(&fonso, kind),
            until,
        }),
        Wish::EndQuiet { fonso, kind } => phone_changes::Tap::ClearDnd(ClearDnd {
            whom: whom(&fonso, kind),
        }),
    }
}

fn refused(code: &str, reasons: Option<Reasons>) -> End {
    End::Refused(match OnAMove::of(code) {
        Some(OnAMove::Frozen | OnAMove::NoSettings | OnAMove::Released) => Refusal::FonsoMoves,
        Some(OnAMove::NotHere) | None => Refusal::Code {
            code: code.into(),
            reasons,
        },
    })
}

/// What has become of a tap. **An answer can hold a refusal,** because some of these calls answer with `ok: false`, with
/// `outcome: "refused"`, or with a move that goes on.
fn ended(end: &TapEnd) -> End {
    let body = match end {
        TapEnd::Refused { code, detail, .. } => {
            return refused(code, detail.as_deref().and_then(Reasons::of));
        }
        TapEnd::NotSent => return End::NotSent,
        TapEnd::NotStored { .. } => return End::Refused(Refusal::Storage),
        TapEnd::MayHaveRun => return End::NotKnown,
        TapEnd::Done(body) => models::body(body).unwrap_or_default(),
    };
    let text = |name| body.get(name).and_then(Value::as_str);
    if body.get("ok") == Some(&Value::Bool(false)) || text("outcome") == Some("refused") {
        return refused(text("code").unwrap_or_default(), Reasons::in_refusal(&body));
    }
    if let Some(record) = body.get("switch").filter(|its| its.is_object()) {
        let is_stopped = record["state"] == "aborted" || !record["stopped"].is_null();
        if !is_stopped && record["cancellable"] != true {
            return refused(TOO_LATE, None);
        }
    }
    let switch = text("switchId").filter(|switch| !switch.is_empty());
    End::Done {
        switch: switch.map(Arc::from),
    }
}

/// The Fonsos of the tab "Team".
fn members(team: &Team) -> impl Iterator<Item = &FonsoId> {
    let head = team.reports_to.iter().filter_map(|its| match its {
        ReportsTo::You => None,
        ReportsTo::Fonso(member) => Some(member),
    });
    let others = team.reports.iter().chain(&team.in_project);
    head.chain(others).map(|member| &member.fonso)
}

/// The models that the page shows, by their ids.
fn models_on(page: &Page) -> Vec<Arc<str>> {
    let id = |its: &Model| models::id(&its.provider, &its.model);
    let mut ids: Vec<_> = page.setup.model.iter().map(id).collect();
    match &page.setup.move_sheet {
        Some(MoveSheet::Models {
            models: Some(ModelList::Models { models }),
            ..
        }) => ids.extend(models.iter().map(id)),
        Some(MoveSheet::Question(question)) => ids.push(id(&question.model)),
        _ => {}
    }
    ids
}

impl Setup {
    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its, facts: &Facts, now: Now) -> Orders {
        let clocks = phone_setup::Now {
            steady: now.steady,
            real: now.real,
        };
        let mut orders = Vec::new();
        let mut events = VecDeque::from([event]);
        while let Some(event) = events.pop_front() {
            for its in self.rules.handle(event, clocks) {
                match self.order(its, facts, now) {
                    Ok(order) => orders.extend(order),
                    // Nobody else would say the end of what can't even be ordered.
                    Err(end) => events.push_back(end),
                }
            }
        }
        orders
    }

    fn order(
        &mut self,
        its: Does,
        facts: &Facts,
        now: Now,
    ) -> Result<Option<Order<OpenSetup, SetupPage>>, Its> {
        let session_of = |computer| facts.computer_with_key(computer)?.session;
        let call = |its: phone_setup::Call| Call {
            service: its.service,
            operation: its.operation,
            params: its.params,
        };
        Ok(Some(match its {
            Does::Read {
                id,
                computer,
                call: its,
                time,
            } => {
                let session = session_of(&computer).ok_or(Its::Read(id, Came::Nothing))?;
                Order::Ask {
                    number: self.gives(Ordered::Reading(id), computer),
                    session,
                    call: call(its),
                    patience: time,
                }
            }
            Does::Watch {
                id,
                computer,
                call: its,
            } => {
                let session = session_of(&computer).ok_or(Its::WatchEnded(id))?;
                Order::Watch {
                    number: self.gives(Ordered::Watch(id), computer),
                    session,
                    call: call(its),
                }
            }
            Does::Forget(id) => {
                let number = self
                    .takes(&Ordered::Reading(id))
                    .or_else(|| self.takes(&Ordered::Models(id)));
                if let Some(number) = number {
                    self.models_asked.remove(&number);
                }
                return Ok(number.map(Order::Forget));
            }
            Does::EndWatch(id) => return Ok(self.takes(&Ordered::Watch(id)).map(Order::Forget)),
            Does::ReadModels {
                id,
                computer,
                runner,
            } => {
                let Some(session) = session_of(&computer) else {
                    return Err(Its::Models(id, ModelList::Failed));
                };
                let number = self.gives(Ordered::Models(id), computer.clone());
                self.models_asked.insert(
                    number,
                    ModelRead {
                        since: now.steady,
                        computer,
                        harness: runner.harness.clone(),
                        status: None,
                        reasons: None,
                    },
                );
                Order::Ask {
                    number,
                    session,
                    call: models::choices(&runner.module, &runner.harness),
                    patience: self.patience[0].millis(),
                }
            }
            Does::Tap { id, computer, tap } => {
                let computer = facts.computer_with_key(&computer);
                let computer = computer.ok_or(Its::Ended(id, End::NotSent))?.id;
                Order::Tap(Tap {
                    number: self.numbers.give(Ordered::Tap(id)),
                    computer,
                    change: Change::Known(Box::new(known(tap))),
                    until: None,
                })
            }
            Does::Unreadable(operation, why) => Order::Note(format!("{operation}: {why}")),
        }))
    }

    /// A number for a question or a watch.
    fn gives(&mut self, its: Ordered, computer: ComputerKey) -> Number {
        let number = self.numbers.give(its);
        self.open.push((number, computer));
        number
    }

    fn takes(&mut self, its: &Ordered) -> Option<Number> {
        let number = self.numbers.take_its(its)?;
        self.open.retain(|(open, _)| *open != number);
        Some(number)
    }

    // What the core knows

    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Facts, now: Now) -> Orders {
        let mut orders = Vec::new();
        // A page that isn't seen any more says so first, so that nothing is asked for it that is given up at once.
        let front = self.front_of(facts);
        if front.is_none() {
            orders.extend(self.is_in_front(None, facts, now));
        }
        let computers = facts.computers.iter();
        let standings: BTreeMap<_, _> = computers
            .filter_map(|its| Some((its.key.clone(), standing_of(its)?)))
            .collect();
        for (key, (session, _)) in self.told.clone() {
            let now_it_is = standings.get(&key);
            if now_it_is == self.told.get(&key) {
                continue;
            }
            // The rules forget their watch, as if its session had ended. When only the offers are others, it hasn't.
            let goes_on =
                facts.computer_with_key(&key).and_then(|its| its.session) == Some(session);
            if goes_on {
                orders.extend(self.closes_the_watch_at(&key));
            }
            if now_it_is.is_none() {
                self.told.remove(&key);
                let away = Its::Computer(key, Standing::Away);
                orders.extend(self.tells(away, facts, now));
            }
        }
        for (key, standing) in standings {
            if self.told.get(&key) != Some(&standing) {
                let lacks = standing.1.clone();
                self.told.insert(key.clone(), standing);
                let here = Its::Computer(key, Standing::Here { lacks });
                orders.extend(self.tells(here, facts, now));
            }
        }
        let fonsos = fonsos_of(facts);
        if *self.fonsos != *fonsos {
            self.fonsos = fonsos.into();
            orders.extend(self.tells(Its::Fonsos(self.fonsos.clone()), facts, now));
        }
        orders.extend(self.is_in_front(front, facts, now));
        orders
    }

    fn closes_the_watch_at(&mut self, computer: &ComputerKey) -> Orders {
        let numbers = &mut self.numbers;
        let mut orders = Vec::new();
        self.open.retain(|(number, its)| {
            let is_watch = matches!(numbers.get(*number), Some(Ordered::Watch(_)));
            let ends = is_watch && its == computer;
            if ends {
                numbers.take(*number);
                orders.push(Order::Forget(*number));
            }
            !ends
        });
        orders
    }

    /// What of the page the person sees. The page for the chat lies under it and is never uppermost. So it counts as seen as long as no
    /// page of another feature lies over the chat. The one for the panel is seen as long as it's open: another feature's page is a part of the
    /// same panel and is the uppermost one.
    fn front_of(&self, facts: &Facts) -> Option<Front> {
        let (number, open) = self.page.as_ref()?;
        let is_seen = match open.place {
            Place::Chat => facts.in_front && facts.on_top.is_none_or(|on_top| on_top == *number),
            Place::Panel => facts.in_front,
            Place::Team | Place::Setup | Place::Context => facts.is_seen(*number),
        };
        is_seen.then(|| Front {
            fonso: open.fonso.clone(),
            place: open.place,
        })
    }

    fn is_in_front(&mut self, front: Option<Front>, facts: &Facts, now: Now) -> Orders {
        if self.front == front {
            return Vec::new();
        }
        self.front.clone_from(&front);
        self.tells(Its::Front(front), facts, now)
    }

    // The page

    /// The page was closed. The rules have let go of their own questions already, and what is left are those of this file.
    fn is_left(&mut self) -> Orders {
        self.page = None;
        self.names.lets_go();
        self.models_asked.clear();
        let open = std::mem::take(&mut self.open).into_iter();
        let numbers = open.map(|(number, _)| number);
        numbers
            .inspect(|number| {
                self.numbers.take(*number);
            })
            .map(Order::Forget)
            .collect()
    }

    /// Asks for the names of the models on the page that nobody has said yet.
    fn asks_for_names(&mut self, facts: &Facts, now: Now) -> Option<Order<OpenSetup, SetupPage>> {
        self.front.as_ref()?;
        let page = self.its.as_ref()?;
        let computer = facts.computer_with_key(page.computer.as_ref()?)?;
        let session = computer.session?;
        let service = phone_wire::services::OCCIPITAL;
        if computer.offers.of(service, "display.model_names") != Offer::Yes {
            return None;
        }
        let call = self.names.asks(models_on(page))?;
        self.asked_at = now.steady;
        Some(Order::Ask {
            number: self.gives(Ordered::Names, computer.key.clone()),
            session,
            call,
            patience: self.patience[1].millis(),
        })
    }

    /// The pictures and the page go behind everything else, and only when they are others.
    fn with_the_page(&mut self, mut orders: Orders, facts: &Facts) -> Orders {
        let Some((number, open)) = &self.page else {
            return orders;
        };
        let head = Portrait {
            of: Whose::Fonso(open.fonso.clone()),
            size: PortraitSize::Head,
        };
        let members = self.its.iter().flat_map(|its| members(&its.team));
        let (rows, faces) = faces_of(members.cloned(), facts);
        let portraits: Vec<_> = [head.clone()].into_iter().chain(rows).collect();
        if self.portraits != portraits {
            self.portraits.clone_from(&portraits);
            orders.push(Order::Portraits(*number, portraits));
        }
        let fonso = facts.fonso(&open.fonso);
        let on = fonso.and_then(|its| facts.computer(its.on?));
        let say = |its: &Arc<Page>| -> Vec<SetupRefused> {
            let Some(computer) = &its.computer else {
                return Vec::new();
            };
            let refused = its.unknown_refusals().filter_map(|(of, reasons)| {
                let trouble = causes::say(facts, computer, PREFRONTAL, Wanted::Change, reasons)?;
                Some(SetupRefused { of, trouble })
            });
            refused.collect()
        };
        let mut its = self.its.clone();
        if let Some(page) = &mut its
            && let Some(MoveSheet::Models {
                models: Some(ModelList::NothingToChoose(phone_programs::ModelsWhy::Program(line))),
                ..
            }) = &page.setup.move_sheet
            && let Some(explanation) = self.installations.explains(line, facts)
            && let Some(MoveSheet::Models {
                models: Some(ModelList::NothingToChoose(phone_programs::ModelsWhy::Program(line))),
                ..
            }) = &mut Arc::make_mut(page).setup.move_sheet
        {
            line.explanation = Some(explanation);
        }
        let stopped_explanation = its.as_mut().and_then(|page| {
            if open.place != Place::Setup {
                return None;
            }
            let reasons = self.rules.stopped_move_reasons(page)?;
            let names = causes::KnownNames::new(facts, page.computer.as_ref()?);
            let mut view = names.view(PREFRONTAL);
            view.fonso = Some(page.fonso.as_str());
            view.changes = true;
            let Trouble { says, help, .. } = reasons.show_explanation(&view, None)?;
            if let Some(card) = &page.setup.card
                && matches!(card.state, MoveState::Stopped { says: Some(_), .. })
                && let Some(card) = &mut Arc::make_mut(page).setup.card
                && let MoveState::Stopped { says, .. } = &mut card.state
            {
                // The shared explanation belongs below the normal stopped heading, not alongside service prose.
                *says = None;
            }
            Some(MoveExplanation { says, help })
        });
        let page = SetupPage {
            refused: self.its.as_ref().map(say).unwrap_or_default().into(),
            stopped_explanation,
            place: open.place,
            name: fonso.and_then(|its| its.name.clone()),
            face: facts.face(&head),
            on: on.map(|its| its.name.clone()),
            is_starting: on.is_some_and(|its| its.session.is_some() && standing_of(its).is_none()),
            its,
            models_trouble: self
                .models_reasons
                .as_ref()
                .and_then(|(computer, reasons)| {
                    match &self.its.as_ref()?.setup.move_sheet {
                        Some(MoveSheet::Models {
                            models: Some(ModelList::NothingToChoose(_)),
                            ..
                        }) => (),
                        Some(MoveSheet::Models {
                            models: Some(ModelList::Models { models }),
                            ..
                        }) if models.is_empty() => (),
                        _ => return None,
                    }
                    models::trouble(facts, computer, reasons)
                }),
            faces: faces.into(),
            models: (self
                .names
                .of(self.its.iter().flat_map(|its| models_on(its))))
            .into(),
        };
        if self.shown.as_ref() != Some(&page) {
            if self
                .shown
                .as_ref()
                .is_none_or(|old| old.models != page.models)
            {
                self.outbox_model_names = Arc::new(
                    page.models
                        .iter()
                        .map(|it| (it.id.clone(), it.name.clone()))
                        .collect(),
                );
            }
            orders.push(Order::Shows(*number, page.clone()));
            self.shown = Some(page);
        }
        orders
    }

    fn answered(
        &mut self,
        number: Number,
        result: Result<Vec<u8>, Failure>,
        facts: &Facts,
        now: Now,
    ) -> Orders {
        self.open.retain(|(open, _)| *open != number);
        let learns = |patience: &mut Patience, since| match &result {
            Ok(_) | Err(Failure::Refused { .. }) => patience.learn(since, now.steady),
            Err(Failure::TooSlow) => patience.was_too_short(),
            Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {}
        };
        let its = match self.numbers.take(number) {
            Some(Ordered::Reading(id)) => Its::Read(id, result.map_or(Came::Nothing, Came::Answer)),
            Some(Ordered::Models(id)) => {
                let Some(mut read) = self.models_asked.remove(&number) else {
                    return Vec::new();
                };
                learns(&mut self.patience[0], read.since);
                let body = result.ok();
                let empty = |why: Option<phone_programs::ModelsWhy>| {
                    why.map_or_else(
                        || ModelList::Models {
                            models: Vec::new().into(),
                        },
                        ModelList::NothingToChoose,
                    )
                };
                if let Some(original) = read.status {
                    self.models_reasons =
                        read.reasons.map(|reasons| (read.computer.clone(), reasons));
                    let why = self.installations.reason(
                        read.computer,
                        &read.harness,
                        original,
                        body.as_deref(),
                        facts,
                        now.steady,
                    );
                    return self.tells(Its::Models(id, empty(why)), facts, now);
                }
                let choices = body.as_deref().and_then(models::read_choices);
                let model = |its: models::Choice| Model {
                    provider: its.provider,
                    model: its.model,
                    // The computer takes its own way of thinking and of paying when none is named.
                    variant: None,
                    service_tier: None,
                };
                let list = match choices {
                    None => ModelList::Failed,
                    Some(choices) if choices.is_empty() => {
                        let original = body.as_deref().and_then(models::read_empty);
                        let reasons = body.as_deref().and_then(models::empty_reasons);
                        if let Some((session, call)) = models::status_on(facts, &read.computer) {
                            let number = self.gives(Ordered::Models(id), read.computer.clone());
                            read.since = now.steady;
                            read.status = Some(original);
                            read.reasons = reasons;
                            self.models_asked.insert(number, read);
                            return vec![Order::Ask {
                                number,
                                session,
                                call,
                                patience: self.patience[0].millis(),
                            }];
                        }
                        self.models_reasons =
                            reasons.map(|reasons| (read.computer.clone(), reasons));
                        empty(self.installations.reason(
                            read.computer,
                            &read.harness,
                            original,
                            None,
                            facts,
                            now.steady,
                        ))
                    }
                    Some(choices) => {
                        self.models_reasons = None;
                        ModelList::Models {
                            models: choices.into_iter().map(model).collect(),
                        }
                    }
                };
                Its::Models(id, list)
            }
            Some(Ordered::Names) => {
                learns(&mut self.patience[1], self.asked_at);
                self.names.heard(&result, now.steady);
                return Vec::new();
            }
            Some(Ordered::Watch(_) | Ordered::Tap(_)) | None => return Vec::new(),
        };
        self.tells(its, facts, now)
    }

    /// `None` for what isn't for the rules.
    fn does(&mut self, did: OnSetup) -> Option<Its> {
        Some(match did {
            OnSetup::Turn(place) => {
                if let Some((_, open)) = &mut self.page {
                    open.place = place;
                }
                return None;
            }
            OnSetup::Zone(zone) => Its::Zone(zone),
            OnSetup::ReadAnew => Its::ReadAnew,
            OnSetup::OpenPlan => Its::OpenPlan,
            OnSetup::ClosePlan => Its::ClosePlan,
            OnSetup::Apply { generation, button } => Its::Apply {
                generation,
                when: button.when(),
            },
            OnSetup::OpenMove => Its::OpenMove,
            OnSetup::CloseMove => Its::CloseMove,
            OnSetup::ChooseHarness { harness } => Its::ChooseHarness(harness),
            OnSetup::ChooseModel(model) => Its::ChooseModel(model),
            OnSetup::BackInMove => Its::BackInMove,
            OnSetup::NoticeShown(id) => Its::NoticeShown(id),
            OnSetup::Confirm(id) => Its::Confirm(id),
            OnSetup::TryAgain { switch } => Its::TryAgain(switch),
            OnSetup::StopMove { switch } => Its::StopMove(switch),
            OnSetup::Quieten(kind, until) => Its::Quieten(kind, until),
            OnSetup::EndQuiet(kind) => Its::EndQuiet(kind),
        })
    }
}

impl Feature for Setup {
    const NAME: &'static str = "setup";
    // All of its taps are known to `phone-changes`.
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    // The rules hold the last three Fonsos in memory, and an old plan or move from before the start would only look like a new one.
    const KEEPS: usize = 0;
    const TELLS: &'static [ToldKind] = &[ToldKind::Personas];
    type Open = OpenSetup;
    type Input = OnSetup;
    type Page = SetupPage;

    // It needs no chance: a plan and a move are named by the computer's own numbers.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(&mut self, event: Event<OpenSetup, OnSetup>, facts: &Arc<Facts>, now: Now) -> Orders {
        let mut orders = Vec::new();
        let its = match event {
            Event::Opened(number, open) => {
                let zone = open.zone.clone();
                self.page = Some((number, open));
                (self.its, self.shown, self.portraits) = (None, None, Vec::new());
                Some(Its::Zone(zone))
            }
            Event::Closed(_) => {
                orders.extend(self.is_in_front(None, facts, now));
                orders.extend(self.is_left());
                None
            }
            Event::Input(_, did) => {
                // A tap is about the page as it was, and the rules have to know first what is new.
                orders.extend(self.looks_around(facts, now));
                self.does(did)
            }
            Event::Answered(number, result) => {
                orders.extend(self.looks_around(facts, now));
                orders.extend(self.answered(number, result, facts, now));
                None
            }
            Event::Frame(number, body) => match self.numbers.get(number) {
                Some(Ordered::Watch(id)) => Some(Its::Notice(*id, body)),
                _ => None,
            },
            Event::WatchEnded(number, _) => {
                self.open.retain(|(open, _)| *open != number);
                match self.numbers.take(number) {
                    Some(Ordered::Watch(id)) => Some(Its::WatchEnded(id)),
                    _ => None,
                }
            }
            Event::Tapped(number, end) => match self.numbers.take(number) {
                Some(Ordered::Tap(id)) => Some(Its::Ended(id, ended(&end))),
                _ => None,
            },
            Event::Wakes => {
                self.names.looks_at_the_time(now.steady);
                Some(Its::Tick)
            }
            // What was typed is nothing here, and a yes leaves in the moment in which it's given.
            Event::Facts
            | Event::Locked
            | Event::WatchStands(_)
            | Event::Signed(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Found(..)
            | Event::Said(..)
            | Event::Fetched(..) => None,
        };
        // The facts can be newer than the last word about them, so the rules hear of them before everything else.
        orders.extend(self.looks_around(facts, now));
        if let Some(its) = its {
            orders.extend(self.tells(its, facts, now));
        }
        if let Some(page) = self.rules.page()
            && self.its.as_deref() != Some(&page)
        {
            self.its = Some(Arc::new(page));
        }
        let mut personas: Vec<_> = self
            .rules
            .persona_details()
            .filter(|(_, _, active, pending)| active.is_some() || pending.is_some())
            .map(|(fonso, computer, active, pending)| PersonaDetails {
                fonso: fonso.clone(),
                computer: computer.clone(),
                active: active.cloned(),
                pending: pending.cloned(),
            })
            .collect();
        personas.sort_by(|a, b| (&a.fonso, &a.computer).cmp(&(&b.fonso, &b.computer)));
        if personas.as_slice() != &*self.personas {
            self.personas = personas.into();
            orders.push(Order::Tells(Told::Personas(self.personas.clone())));
        }
        orders.extend(self.asks_for_names(facts, now));
        self.with_the_page(orders, facts)
    }

    fn wake_at(&self) -> Option<Millis> {
        let names = self.names.wake_at().filter(|_| self.page.is_some());
        self.rules.wake_at().into_iter().chain(names).min()
    }

    fn outbox_model_names(&self) -> Option<&Arc<causes::outbox::ModelNames>> {
        self.shown.as_ref()?;
        Some(&self.outbox_model_names)
    }
}

#[cfg(test)]
mod tests {
    use phone_causes::fakes::without_causes;

    use super::*;

    /// The recorded refusals of a move come to the same with and without causes, which only stand beside the code.
    #[test]
    fn a_refused_move_is_read_the_same_with_and_without_causes() {
        let fixtures = concat!(env!("CARGO_MANIFEST_DIR"), "/../phone-setup/fixtures");
        let mut with_causes = 0;
        for folder in ["harness-switch-app-v1", "harness-switch-app-v2"] {
            for file in std::fs::read_dir(format!("{fixtures}/{folder}")).expect("the folder") {
                let path = file.expect("a file").path();
                let recorded = std::fs::read(&path).expect("it can be read");
                let Ok(recorded) = serde_json::from_slice::<Value>(&recorded) else {
                    continue;
                };
                let replies = recorded.get("replies").and_then(Value::as_array);
                let reply = replies.map_or(&recorded["reply"], |all| &all[0]);
                if reply["detail"]["causes"].is_null() {
                    continue;
                }
                let end = |reply: &Value| {
                    ended(&TapEnd::Refused {
                        code: reply["code"].as_str().expect("a code").into(),
                        detail: Some(reply["detail"].to_string().into_bytes()),
                        message: None,
                    })
                };
                with_causes += 1;
                let mut now = end(reply);
                if let End::Refused(Refusal::Code { reasons, .. }) = &mut now {
                    assert!(reasons.take().is_some(), "{path:?}");
                }
                assert_eq!(now, end(&without_causes(reply)), "{path:?}");
            }
        }
        assert_eq!(with_causes, 13);
    }
}
