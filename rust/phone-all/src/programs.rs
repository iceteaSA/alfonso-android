//! Joins [`phone_programs`], installing and setting up programs on a computer, to the core.
//!
//! **The page has no place of its own on the screen.** The cards stand in a chat, what a sign-in needs stands below its row, and only
//! the sheet lies over them. So the page is open as long as one of these places is on the screen, and it's never needed that it lies
//! uppermost: which cards and rows are in sight the screen says itself.

use std::sync::Arc;

use phone_feature::causes::KnownNames;
use phone_feature::{
    Call, Change, Computer, ComputerId, ComputerKey, ComputerName, Event, Facts, Failure, Feature,
    LONGEST_CHECK, Lane, Millis, Now, Numbers, Offer, Order, PageNumber, Random, Session, Tap,
    TapEnd,
};
use phone_programs::{
    Button, Came, Card, CardId, End, Event as Its, InstallId, Needs, Offers, Order as Wants,
    PageId, Program, Programs as Rules, ReadId, Sheet, Shown,
};
use phone_wire::services::THALAMUS;

const STATUS: &str = "harness.status";
const INSTALL: &str = "harness.install";

pub(crate) fn offers_on(its: &Computer) -> Option<Offers> {
    let [status, install] = [STATUS, INSTALL].map(|operation| its.offers.of(THALAMUS, operation));
    // As long as one of them isn't known, the rules would take it for a no.
    (status != Offer::NotKnownYet && install != Offer::NotKnownYet).then_some(Offers {
        status: status == Offer::Yes,
        install: install == Offer::Yes,
    })
}

type Orders = Vec<Order<OpenPrograms, ProgramsPage>>;

/// What is on the screen when the page opens. A new core knows nothing of the last one, so all of it is here and not only in
/// [`OnPrograms`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenPrograms {
    /// Every message of the chat that has stopped because of a program.
    pub refused: Vec<RefusedMessage>,
    /// The cards and the rows of sign-ins that are in sight.
    pub in_sight: Vec<Shown>,
    /// The sheet, if it's to be open at once.
    pub sheet: Option<(ComputerKey, Program)>,
}

/// A message that a computer has refused because a program is missing there or doesn't work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefusedMessage {
    /// The message.
    pub card: CardId,
    /// The computer that has refused it.
    pub computer: ComputerKey,
    /// The program that the refusal names, if it names one.
    pub program: Option<Program>,
    /// What the computer calls the program that the chat runs on. It's the missing one when the refusal names none.
    pub harness: Arc<str>,
    /// There is a copy, and it doesn't work.
    pub is_broken: bool,
}

/// What the person does, and what the screen knows before the core.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnPrograms {
    /// A message was refused just now.
    Refused(RefusedMessage),
    /// This message has gone out again, or it isn't there any more.
    CardGone(CardId),
    /// These cards and rows are in sight now, always all of them. None when another page covers the place.
    InSight(Vec<Shown>),
    /// They have pressed "Try again" on a card or a row that couldn't be read. That installs nothing.
    LookAgain,
    /// They want to see the sheet about this program. That installs nothing.
    OpenSheet(ComputerKey, Program),
    /// They have pressed a button of the sheet, or have put it away, which is a [`Button::Close`].
    Press(PageId, Button),
}

/// The page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramsPage {
    /// The card of each message that was refused, in sight or not. One whose computer isn't paired any more has none.
    pub cards: Arc<[CardOfMessage]>,
    /// What each sign-in that is in sight needs.
    pub sign_ins: Arc<[NeedsOfSignIn]>,
    /// The sheet, if it's open.
    pub sheet: Option<Arc<Sheet>>,
    /// What the computers are called, in the order of pairing. The cards and the sheet only have their keys.
    pub computers: Arc<[(ComputerKey, Arc<ComputerName>)]>,
}

/// The card of a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardOfMessage {
    /// The message.
    pub id: CardId,
    /// Its card.
    pub card: Card,
}

/// What a sign-in needs on one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeedsOfSignIn {
    /// The computer.
    pub computer: ComputerKey,
    /// The sign-in, by the computer's name for it.
    pub sign_in: Arc<str>,
    /// What it needs there.
    pub needs: Needs,
}

/// What a number of ours stands for, and at which computer. The ids are the crate's own.
#[derive(Clone, Debug, PartialEq)]
enum Ordered {
    Read(ReadId, ComputerKey),
    Install(InstallId, ComputerKey),
}

/// The rules for all computers, for as long as the core lives: an install goes on when nobody looks.
#[derive(Debug, Default)]
pub struct Programs {
    rules: Rules,
    numbers: Numbers<Ordered>,
    /// The computers as the rules were told of them last.
    computers: Vec<Known>,
    page: Option<Opened>,
}

#[derive(Debug)]
struct Known {
    id: ComputerId,
    key: ComputerKey,
    session: Option<Session>,
    /// What it offers in this session. `None` until it has said it.
    offers: Option<Offers>,
    /// The reading that is under way.
    reading: Option<ReadId>,
}

#[derive(Debug)]
struct Opened {
    number: PageNumber,
    cards: Vec<CardId>,
    in_sight: Vec<Shown>,
    /// What the screen has got last.
    shown: Option<ProgramsPage>,
}

impl Programs {
    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its, now: Now) -> Orders {
        let wants = self.rules.handle(event, now.steady);
        let orders = wants.into_iter().filter_map(|want| self.order(want));
        orders.collect()
    }

    fn tells_all(&mut self, events: Vec<Its>, now: Now) -> Orders {
        let orders = events.into_iter().flat_map(|its| self.tells(its, now));
        orders.collect()
    }

    fn order(&mut self, want: Wants) -> Option<Order<OpenPrograms, ProgramsPage>> {
        let call = |its: phone_programs::Call| Call {
            service: its.service,
            operation: its.operation,
            params: its.params,
        };
        let mut computers = self.computers.iter_mut();
        Some(match want {
            Wants::Read {
                id,
                computer,
                call: its,
                time,
            } => {
                let known = computers.find(|known| known.key == computer)?;
                // The rules only read where they know of a session.
                let session = known.session?;
                known.reading = Some(id);
                Order::Ask {
                    number: self.numbers.give(Ordered::Read(id, computer)),
                    session,
                    call: call(its),
                    patience: time,
                }
            }
            Wants::Install {
                id,
                computer,
                call: its,
            } => {
                let known = computers.find(|known| known.key == computer)?;
                Order::Tap(Tap {
                    computer: known.id,
                    number: self.numbers.give(Ordered::Install(id, computer)),
                    change: Change::Call {
                        expects: &[],
                        // One after the other for each program, and only the program stands in the parameters.
                        lane: Lane::InTurn(its.params.clone()),
                        call: call(its),
                        // The computer asks the person before it answers.
                        check: Some(LONGEST_CHECK),
                    },
                    until: None,
                })
            }
            // Which computer it was is nobody's business in a record.
            Wants::Note(_, unexpected) => Order::Note(unexpected.to_string()),
        })
    }

    /// Tells the rules what is new in the facts.
    fn looks_at(&mut self, facts: &Facts, now: Now) -> Orders {
        let mut news = Vec::new();
        let ids = self.computers.iter().map(|known| known.id);
        if !ids.eq(facts.computers.iter().map(|its| its.id)) {
            let mut old = std::mem::take(&mut self.computers);
            old.retain(|known| facts.computer(known.id).is_some());
            // One that was paired anew has the same key and another number. What it said before is gone, so the rules hear first
            // that it isn't there.
            news.push(Its::Paired(
                old.iter().map(|known| known.key.clone()).collect(),
            ));
            for its in facts.computers.iter() {
                let known = old.iter().position(|known| known.id == its.id);
                let known = known.map(|at| old.swap_remove(at));
                self.computers.push(known.unwrap_or_else(|| Known {
                    id: its.id,
                    key: its.key.clone(),
                    session: None,
                    offers: None,
                    reading: None,
                }));
            }
            let keys = facts.computers.iter().map(|its| its.key.clone());
            news.push(Its::Paired(keys.collect()));
        }
        for (known, its) in self.computers.iter_mut().zip(facts.computers.iter()) {
            let key = || known.key.clone();
            if known.session != its.session {
                news.push(match its.session {
                    Some(_) => Its::SessionUp(key()),
                    None => Its::SessionDown(key()),
                });
                (known.session, known.offers) = (its.session, None);
            }
            let Some(offers) = offers_on(its) else {
                continue;
            };
            if its.session.is_some() && known.offers != Some(offers) {
                news.push(Its::Offers(known.key.clone(), offers));
                known.offers = Some(offers);
            }
        }
        news.push(Its::Front(facts.in_front));
        self.tells_all(news, now)
    }

    fn opened(&mut self, number: PageNumber, what: OpenPrograms, now: Now) -> Orders {
        self.page = Some(Opened {
            number,
            cards: Vec::new(),
            in_sight: Vec::new(),
            shown: None,
        });
        let refused = what.refused.into_iter().map(OnPrograms::Refused);
        let in_sight = [OnPrograms::InSight(what.in_sight)];
        let sheet = what.sheet;
        let sheet = sheet.map(|(computer, program)| OnPrograms::OpenSheet(computer, program));
        let all: Vec<_> = refused.chain(in_sight).chain(sheet).collect();
        all.into_iter()
            .flat_map(|input| self.input(input, now))
            .collect()
    }

    fn input(&mut self, input: OnPrograms, now: Now) -> Orders {
        let Some(page) = &mut self.page else {
            return Vec::new();
        };
        let its = match input {
            OnPrograms::Refused(its) => {
                if !page.cards.contains(&its.card) {
                    page.cards.push(its.card.clone());
                }
                Its::Refused {
                    card: its.card,
                    computer: its.computer,
                    harness: match &its.program {
                        Some(program) => program.word().into(),
                        None => its.harness,
                    },
                    is_broken: its.is_broken,
                }
            }
            OnPrograms::CardGone(card) => {
                page.cards.retain(|its| *its != card);
                Its::CardGone(card)
            }
            OnPrograms::InSight(shown) => {
                page.in_sight.clone_from(&shown);
                Its::InSight(shown)
            }
            OnPrograms::LookAgain => {
                // Only what comes into sight is read, so it goes out of sight for a moment.
                let shown = page.in_sight.clone();
                let events = vec![Its::InSight(Vec::new()), Its::InSight(shown)];
                return self.tells_all(events, now);
            }
            OnPrograms::OpenSheet(computer, program) => Its::Open { computer, program },
            OnPrograms::Press(page, button) => Its::Press(page, button),
        };
        self.tells(its, now)
    }

    /// Nobody looks any more. An install that was asked for goes on.
    fn closed(&mut self, now: Now) -> Orders {
        // First of all, or one of the others could still ask for a reading.
        let mut news = vec![Its::Front(false), Its::InSight(Vec::new())];
        let sheet = self.rules.sheet();
        news.extend(sheet.map(|sheet| Its::Press(sheet.id, Button::Close)));
        // The next page names its messages itself.
        let cards = self.page.take().map(|page| page.cards);
        news.extend(cards.into_iter().flatten().map(Its::CardGone));
        let mut orders = self.tells_all(news, now);
        let mut ended = Vec::new();
        for known in &mut self.computers {
            if let Some(id) = known.reading.take() {
                let number = self.numbers.take_its(&Ordered::Read(id, known.key.clone()));
                orders.extend(number.map(Order::Forget));
                // No answer comes for what was forgotten, and the rules wait for one.
                ended.push(Its::Read(id, Came::Nothing));
            }
        }
        orders.extend(self.tells_all(ended, now));
        orders
    }

    fn answered(
        &mut self,
        id: ReadId,
        computer: &ComputerKey,
        result: Result<Vec<u8>, Failure>,
        facts: &Facts,
    ) -> Its {
        for known in &mut self.computers {
            known.reading.take_if(|reading| *reading == id);
        }
        let came = match result {
            Ok(body) => Came::Answer(body),
            Err(Failure::Refused { .. }) if is_not_offered(computer, STATUS, facts) => {
                Came::NotOffered
            }
            Err(Failure::Refused { code, .. }) => Came::Refused(code),
            Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {
                Came::Nothing
            }
        };
        Its::Read(id, came)
    }

    /// The page goes behind everything else, whole, if it's another one than before.
    fn with_the_page(&mut self, mut orders: Orders, facts: &Facts) -> Orders {
        let Some(page) = &mut self.page else {
            return orders;
        };
        let rules = &self.rules;
        let cards = page.cards.iter().filter_map(|id| {
            let (id, mut card) = (id.clone(), rules.card(id)?);
            if !card.could_not_be_read {
                let computer = card.line.computer.clone();
                let names = KnownNames::new(facts, &computer);
                rules.explain_line(&mut card.line, &names.view(THALAMUS));
            }
            Some(CardOfMessage { id, card })
        });
        let sign_ins = page.in_sight.iter().filter_map(|shown| match shown {
            Shown::Card(_) => None,
            Shown::SignIn { computer, sign_in } => {
                let mut needs = rules.needs(computer, sign_in);
                let names = KnownNames::new(facts, computer);
                let view = names.view(THALAMUS);
                for line in &mut needs.lines {
                    rules.explain_line(line, &view);
                }
                Some(NeedsOfSignIn {
                    computer: computer.clone(),
                    sign_in: sign_in.clone(),
                    needs,
                })
            }
        });
        let computers = facts.computers.iter();
        let sheet = rules.sheet().cloned().map(|mut sheet| {
            let computer = sheet.computer.clone();
            let names = KnownNames::new(facts, &computer);
            let mut view = names.view(THALAMUS);
            view.changes = matches!(sheet.page, phone_programs::Page::Refused(_));
            rules.explain_sheet(&mut sheet, &view);
            Arc::new(sheet)
        });
        let new = ProgramsPage {
            cards: cards.collect(),
            sign_ins: sign_ins.collect(),
            sheet,
            computers: computers
                .map(|its| (its.key.clone(), its.name.clone()))
                .collect(),
        };
        if page.shown.as_ref() != Some(&new) {
            page.shown = Some(new.clone());
            orders.push(Order::Shows(page.number, new));
        }
        orders
    }
}

/// Only the computer's own list says that it doesn't let this phone do something. In its first seconds, and while a service of it
/// starts anew, the same refusal means nothing.
fn is_not_offered(computer: &ComputerKey, operation: &str, facts: &Facts) -> bool {
    let its = facts.computer_with_key(computer);
    its.is_some_and(|its| its.offers.of(THALAMUS, operation) == Offer::No)
}

fn ended(id: InstallId, computer: &ComputerKey, end: TapEnd, facts: &Facts) -> Its {
    let end = match end {
        TapEnd::Done(body) => End::Answer(body),
        TapEnd::Refused { .. } if is_not_offered(computer, INSTALL, facts) => End::NotOffered,
        TapEnd::Refused {
            code,
            message,
            detail,
        } => End::Refused {
            code,
            message,
            detail,
        },
        TapEnd::NotSent | TapEnd::NotStored { .. } => End::NotSent,
        TapEnd::MayHaveRun => End::NotKnown,
    };
    Its::Ended(id, end)
}

impl Feature for Programs {
    const NAME: &'static str = "programs";
    const CHANGES: &'static [(&'static str, &'static str)] = &[(THALAMUS, INSTALL)];
    // How a program stands is read whenever somebody looks. An old word about it would only mislead.
    const KEEPS: usize = 0;
    type Open = OpenPrograms;
    type Input = OnPrograms;
    type Page = ProgramsPage;

    // The computer joins two requests for the same program by itself, so an install has no key.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(
        &mut self,
        event: Event<OpenPrograms, OnPrograms>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        if let Event::Closed(_) = event {
            return self.closed(now);
        }
        // The facts can be newer than the last word about them, and an order for a session that is over would be lost.
        let mut orders = self.looks_at(facts, now);
        orders.extend(match event {
            Event::Opened(number, what) => self.opened(number, what, now),
            Event::Input(_, input) => self.input(input, now),
            Event::Answered(number, result) => match self.numbers.take(number) {
                Some(Ordered::Read(id, computer)) => {
                    let its = self.answered(id, &computer, result, facts);
                    self.tells(its, now)
                }
                _ => Vec::new(),
            },
            Event::Tapped(number, end) => match self.numbers.take(number) {
                Some(Ordered::Install(id, computer)) => {
                    self.tells(ended(id, &computer, end, facts), now)
                }
                _ => Vec::new(),
            },
            Event::Wakes => self.tells(Its::Tick, now),
            // Nothing is watched, kept or signed. An install is on its way as soon as it's pressed, so the lock finds no yes that
            // waits here, and the computer asks by itself who is there.
            Event::Facts
            | Event::Closed(_)
            | Event::Frame(..)
            | Event::WatchStands(_)
            | Event::WatchEnded(..)
            | Event::Signed(..)
            | Event::Found(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Said(..)
            | Event::Fetched(..)
            | Event::Locked => Vec::new(),
        });
        self.with_the_page(orders, facts)
    }

    fn wake_at(&self) -> Option<Millis> {
        self.rules.wake_at()
    }
}
