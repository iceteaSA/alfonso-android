//! Installing a program in the toy world, with the answers that were recorded.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::{Arc, LazyLock};

use phone_all::{OnPrograms, OpenPrograms, Programs, ProgramsPage, RefusedMessage};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, Change, ComputerId, ComputerKey, Event, Facts, Failure, Feature, Lane, Now, Number,
    Offers, Order, Random, Tap, TapEnd,
};
use phone_programs::{
    Button, CardId, FailedWhy, InstallKind, NoInstall, OpenWith, Page, PageId, Program, Refusal,
    Says, Shown,
};
use serde_json::{Value, json};

use crate::by_hand::studio;

const THALAMUS: &str = "thalamus-harness";
const STATUS: &str = "harness.status";
const INSTALL: &str = "harness.install";

/// Each program's name in status and in chats, and a sign-in to check for that program.
const PROGRAMS: [(&str, &str, &str); 2] = [
    ("claude-code", "claude-code", "oauth:anthropic"),
    ("opencode", "opencode2", "apikey:opencode-zen"),
];

/// How a program stands on a computer. Each has a recorded row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Stands {
    Missing,
    Begins,
    IsHalfway,
    IsReady,
    HasFailed,
    /// The settings of the computer name a copy that doesn't work. It was only recorded for Claude Code.
    IsBroken,
}

use Stands::*;

macro_rules! sample {
    ($name:literal) => {
        read(include_str!(concat!(
            "../../../phone-programs/fixtures/thalamus-harness-install-",
            $name,
            ".reply.json"
        )))
    };
}

fn read(text: &str) -> Value {
    serde_json::from_str(text).expect("a sample is JSON")
}

/// The answer of a paired phone, in which the rows are exchanged.
static STATUS_OF_ALL: LazyLock<Value> = LazyLock::new(|| sample!("phone-v1.1/status"));

static ROWS: LazyLock<BTreeMap<(usize, Stands), Value>> = LazyLock::new(|| {
    let row = |mut sample: Value, at: usize| sample["result"]["harnesses"][at].take();
    let begins = |mut sample: Value| sample["result"].take();
    BTreeMap::from([
        ((0, Missing), row(STATUS_OF_ALL.clone(), 0)),
        ((0, Begins), begins(sample!("phone-v1.1/install"))),
        ((0, IsHalfway), row(sample!("v1.6/download-in-progress"), 0)),
        ((0, IsReady), row(sample!("v1.6/status-ready"), 0)),
        ((0, HasFailed), row(sample!("v1.6/download-failed"), 0)),
        ((0, IsBroken), row(sample!("v1.6/explicit-known-broken"), 0)),
        ((1, Missing), row(sample!("v1.6/opencode-before"), 2)),
        ((1, Begins), begins(sample!("v1.6/opencode-install"))),
        ((1, IsHalfway), row(sample!("v1.6/opencode-in-progress"), 2)),
        ((1, IsReady), row(sample!("v1.6/opencode-ready"), 2)),
        ((1, HasFailed), row(sample!("v1.6/opencode-failed"), 2)),
    ])
});

/// What the page was told since the core has begun.
#[derive(Clone, Default)]
struct Told {
    cards: BTreeMap<CardId, (ComputerKey, usize)>,
    in_sight: Vec<Shown>,
    /// What some computer has said that it's ready.
    ready: BTreeSet<(ComputerKey, usize)>,
}

/// What has to happen in all these lives, or they show nothing.
#[derive(Debug, Default)]
struct Counts {
    installs: usize,
    declined: usize,
    ready_sheets: usize,
    ready_cards: usize,
    failed: usize,
    known_needs: usize,
}

/// What the computers have: their programs.
struct Computers {
    there: BTreeMap<ComputerKey, [Stands; 2]>,
    opened: Option<OpenPrograms>,
    told: RefCell<Told>,
    /// The number of a page of the sheet that isn't there any more, for a late tap.
    last_page: Option<PageId>,
    presses: usize,
    /// How many requests have arrived.
    installs: usize,
    /// At the computer the person says no to every third request. This says to which one first.
    declines: usize,
    counts: Rc<RefCell<Counts>>,
}

fn number_of(program: &Program) -> usize {
    let mut names = PROGRAMS.iter();
    names
        .position(|(name, ..)| Program::named(name) == *program)
        .expect("one of the two")
}

impl Computers {
    fn new(dice: &mut Dice, counts: &Rc<RefCell<Counts>>) -> Self {
        let mut computers = Self {
            there: BTreeMap::new(),
            opened: None,
            told: RefCell::default(),
            last_page: None,
            presses: 0,
            installs: 0,
            declines: dice.below(3),
            counts: counts.clone(),
        };
        for computer in 1..=3 {
            let its = [0, 1].map(|program| some(program, dice));
            computers
                .there
                .insert(format!("{computer:064x}").into(), its);
        }
        computers
    }

    /// A message to one of the programs that was refused. Some are old, and the program is there by now.
    fn refused(&self, computer: &ComputerKey, dice: &mut Dice) -> RefusedMessage {
        let program = dice.below(2);
        let name = format!("{}-{program}-{}", computer.as_str(), dice.below(2));
        RefusedMessage {
            card: CardId(name.into()),
            computer: computer.clone(),
            program: None,
            harness: PROGRAMS[program].1.into(),
            is_broken: self.there[computer][program] == IsBroken,
        }
    }

    fn in_sight(&self, cards: &[CardId], facts: &[ComputerKey], dice: &mut Dice) -> Vec<Shown> {
        let cards = cards.iter().cloned().map(Shown::Card);
        let sign_ins = facts.iter().flat_map(|computer| {
            PROGRAMS.map(|(.., sign_in)| Shown::SignIn {
                computer: computer.clone(),
                sign_in: sign_in.into(),
            })
        });
        let all: Vec<Shown> = cards.chain(sign_ins).collect();
        all.into_iter().filter(|_| dice.once_in(3)).collect()
    }

    fn status(&self, computer: &ComputerKey) -> Value {
        let mut status = STATUS_OF_ALL.clone();
        for (at, stands) in [0, 2].into_iter().zip(self.there[computer]) {
            status["result"]["harnesses"][at] = ROWS[&(at / 2, stands)].clone();
        }
        status
    }

    /// Whether this is what a line has to say when the computer has answered.
    fn says(&self, computer: &ComputerKey, program: usize, says: &Says) -> bool {
        match (self.there[computer][program], says) {
            (Missing, Says::Missing) | (IsReady, Says::Ready) => true,
            (HasFailed, Says::Failed(why)) => *why == FailedWhy::WrongFile,
            (IsBroken, Says::Broken { version, reason }) => {
                let row = &ROWS[&(0, IsBroken)];
                version.as_deref() == row["version"].as_str()
                    && reason.as_ref().map(|its| its.as_str()) == row["reason"].as_str()
            }
            // Nothing runs any more when somebody has looked at it for so long.
            _ => false,
        }
    }

    fn sheet_says(&self, computer: &ComputerKey, program: usize, page: &Page) -> bool {
        let row = |stands| &ROWS[&(program, stands)];
        match (self.there[computer][program], page) {
            (IsReady, Page::Ready) => true,
            (Missing, Page::Asks { size }) => *size == row(Missing)["download_bytes"].as_u64(),
            (HasFailed, Page::Failed { why, reason }) => {
                *why == FailedWhy::WrongFile
                    && reason.as_ref().map(|its| its.as_str()) == row(HasFailed)["reason"].as_str()
            }
            (IsBroken, Page::NoInstall(NoInstall::NamedInSettings { reason })) => {
                reason.as_ref().map(|its| its.as_str()) == row(IsBroken)["reason"].as_str()
            }
            // What became of a press stays until the person goes on. It never hides that the program is there.
            (Missing | HasFailed | IsBroken, Page::NotSent | Page::NotConfirmed) => {
                self.presses > 0
            }
            (Missing | HasFailed | IsBroken, Page::Refused(why)) => {
                let is_from_here = matches!(
                    why,
                    // The computer's no, and that of the toy world.
                    Refusal::NotVerified | Refusal::Other | Refusal::NamedInSettings { .. }
                );
                self.presses > 0 && is_from_here
            }
            _ => false,
        }
    }
}

fn some(program: usize, dice: &mut Dice) -> Stands {
    let all = [Missing, Begins, IsHalfway, IsReady, HasFailed, IsBroken];
    all[dice.below(all.len() - program)]
}

fn keys(facts: &Facts) -> Vec<ComputerKey> {
    facts.computers.iter().map(|its| its.key.clone()).collect()
}

impl Toy for Computers {
    type Feature = Programs;

    fn begins(&self, random: Random) -> Programs {
        // The screen opens its page once more with what it had.
        let mut told = Told::default();
        if let Some(what) = &self.opened {
            told.opens(what);
        }
        *self.told.borrow_mut() = told;
        Programs::new(random)
    }

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenPrograms> {
        let computers = keys(facts);
        let refused: Vec<_> = (0..dice.below(4))
            .filter_map(|_| {
                let computer = dice.one_of(&computers)?;
                Some(self.refused(computer, dice))
            })
            .collect();
        let cards: Vec<_> = refused.iter().map(|its| its.card.clone()).collect();
        let sheet = dice.one_of(&computers).filter(|_| dice.once_in(2)).cloned();
        let what = OpenPrograms {
            in_sight: self.in_sight(&cards, &computers, dice),
            refused,
            sheet: sheet.map(|computer| (computer, Program::named(PROGRAMS[dice.below(2)].1))),
        };
        self.told.borrow_mut().opens(&what);
        self.opened = Some(what.clone());
        Some(what)
    }

    fn does(&mut self, page: &ProgramsPage, dice: &mut Dice) -> Option<OnPrograms> {
        let computers: Vec<_> = page.computers.iter().map(|(key, _)| key.clone()).collect();
        if let Some(sheet) = page.sheet.as_ref().filter(|_| !dice.once_in(5)) {
            let last = self.last_page.replace(sheet.id);
            // Now and then the page has turned under the finger.
            let page = last.filter(|_| dice.once_in(4)).unwrap_or(sheet.id);
            // Mostly they go on. The button for that is the last one if there are two.
            let button = match dice.once_in(6) {
                true => sheet.buttons.first()?,
                false => sheet.buttons.last()?,
            };
            let is_yes = matches!(button, Button::Install | Button::SetUp | Button::TryAgain);
            self.presses += usize::from(is_yes);
            return Some(OnPrograms::Press(page, *button));
        }
        let is_unread = page.cards.iter().any(|its| its.card.could_not_be_read);
        if is_unread && dice.once_in(2) {
            return Some(OnPrograms::LookAgain);
        }
        let mut told = self.told.borrow_mut();
        Some(match dice.below(6) {
            0 => {
                let refused = self.refused(dice.one_of(&computers)?, dice);
                told.hears(&refused);
                OnPrograms::Refused(refused)
            }
            1 => {
                let card = dice.one_of(&page.cards)?.id.clone();
                told.cards.remove(&card);
                OnPrograms::CardGone(card)
            }
            2 | 3 => {
                let cards: Vec<_> = told.cards.keys().cloned().collect();
                told.in_sight = self.in_sight(&cards, &computers, dice);
                OnPrograms::InSight(told.in_sight.clone())
            }
            _ => {
                // By the button of a card, or by that of a row below a sign-in.
                let cards = page.cards.iter().map(|its| &its.card.line);
                let rows = page.sign_ins.iter().flat_map(|its| &its.needs.lines);
                let lines: Vec<_> = cards.chain(rows).collect();
                let line = dice.one_of(&lines).filter(|line| line.button.is_some())?;
                OnPrograms::OpenSheet(line.computer.clone(), line.program.clone())
            }
        })
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        assert_eq!(
            (call.service, call.operation, &*call.params),
            (THALAMUS, STATUS, "{}")
        );
        let status = self.status(computer);
        let there = self.there.get_mut(computer).expect("one of the three");
        for (program, stands) in there.iter_mut().enumerate() {
            if *stands == IsReady {
                let mut told = self.told.borrow_mut();
                told.ready.insert((computer.clone(), program));
            }
            // A download goes on from one look to the next.
            *stands = match *stands {
                Begins => IsHalfway,
                IsHalfway if (self.installs + program).is_multiple_of(3) => HasFailed,
                IsHalfway => IsReady,
                other => other,
            };
        }
        Said::Body(status.to_string().into())
    }

    fn frame(&mut self, _: &ComputerKey, call: &Call) -> Option<Vec<u8>> {
        panic!("this page watches nothing, and here comes {call:?}");
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        assert_eq!((call.service, call.operation), (THALAMUS, INSTALL));
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let name = params["harness"].as_str().expect("it names a program");
        assert_eq!(params, json!({ "harness": name }));
        let program = number_of(&Program::named(name));
        // The list of a computer has another name for it than a chat, and only this one can be installed.
        assert_eq!(name, PROGRAMS[program].0);
        self.installs += 1;
        let mut counts = self.counts.borrow_mut();
        counts.installs += 1;
        if (self.installs + self.declines).is_multiple_of(3) {
            counts.declined += 1;
            let sample = sample!("phone-v1.1/install-declined");
            return refuses("operator_declined", &sample);
        }
        let there = self.there.get_mut(computer).expect("one of the three");
        let stands = &mut there[program];
        match *stands {
            IsBroken => return refuses("harness_broken", &sample!("v1.6/refusal-harness-broken")),
            Missing | HasFailed => *stands = Begins,
            IsReady => {
                let mut told = self.told.borrow_mut();
                told.ready.insert((computer.clone(), program));
            }
            Begins | IsHalfway => {}
        }
        let row = &ROWS[&(program, *stands)];
        Said::Body(json!({ "result": row }).to_string().into())
    }

    /// Somebody at the computer installs or removes something.
    fn moves(&mut self, dice: &mut Dice) {
        let (computer, program) = (dice.below(3) + 1, dice.below(2));
        let key = ComputerKey::from(format!("{computer:064x}"));
        self.there.get_mut(&key).expect("one of the three")[program] = some(program, dice);
    }

    fn holds(&self, page: Option<&ProgramsPage>, facts: &Facts) -> Result<(), String> {
        if self.installs > self.presses {
            return Err("more was installed than the person has pressed".to_owned());
        }
        let Some(page) = page else { return Ok(()) };
        let told = self.told.borrow();
        let computers = facts.computers.iter();
        if !(computers.map(|its| (&its.key, &its.name)))
            .eq(page.computers.iter().map(|(key, name)| (key, name)))
        {
            return Err("the computers aren't those of the facts".to_owned());
        }
        // One card for each message, and it's about the computer and the program that have refused it.
        let is_paired = |key: &ComputerKey| facts.computer_with_key(key).is_some();
        let there = told.cards.iter().filter(|(_, (key, _))| is_paired(key));
        let there: BTreeMap<_, _> = there
            .map(|(id, (key, program))| (id.clone(), (key.clone(), *program)))
            .collect();
        let shown = page.cards.iter().map(|its| {
            let line = &its.card.line;
            let about = (line.computer.clone(), number_of(&line.program));
            (its.id.clone(), about)
        });
        if shown.clone().count() != there.len() || shown.collect::<BTreeMap<_, _>>() != there {
            return Err("the cards aren't those of the messages that were refused".to_owned());
        }
        let lines = page.cards.iter().map(|its| &its.card.line);
        let ready = lines.filter(|line| line.says == Says::Ready);
        let mut ready: Vec<_> = ready
            .map(|line| (line.computer.clone(), number_of(&line.program)))
            .collect();
        let sheet = page.sheet.iter().filter(|sheet| sheet.page == Page::Ready);
        ready.extend(sheet.map(|its| (its.computer.clone(), number_of(&its.program))));
        match ready.iter().find(|its| !told.ready.contains(its)) {
            None => Ok(()),
            Some(its) => Err(format!("nobody has said that {its:?} is ready")),
        }
    }

    fn is_right(&self, _: &OpenPrograms, page: &ProgramsPage, facts: &Facts) -> Result<(), String> {
        let told = self.told.borrow();
        let mut counts = self.counts.borrow_mut();
        let is_paired = |key: &ComputerKey| facts.computer_with_key(key).is_some();
        for its in page.cards.iter() {
            // Nobody reads for what isn't in sight.
            if !told.in_sight.contains(&Shown::Card(its.id.clone())) {
                continue;
            }
            // The page says itself that it couldn't be read.
            if its.card.could_not_be_read {
                continue;
            }
            let line = &its.card.line;
            let program = number_of(&line.program);
            if !self.says(&line.computer, program, &line.says) {
                let truth = self.there[&line.computer][program];
                return Err(format!("it's {truth:?}, and the card has {:?}", line.says));
            }
            let is_ready = line.says == Says::Ready;
            if its.card.send_again != is_ready {
                return Err("it's offered to send again at the wrong time".to_owned());
            }
            counts.ready_cards += usize::from(is_ready);
        }
        let rows = told.in_sight.iter().filter_map(|shown| match shown {
            Shown::SignIn { computer, sign_in } => Some((computer, sign_in)),
            Shown::Card(_) => None,
        });
        if !(rows.clone()).eq(page
            .sign_ins
            .iter()
            .map(|its| (&its.computer, &its.sign_in)))
        {
            return Err("the rows aren't those that are in sight".to_owned());
        }
        for its in page.sign_ins.iter().filter(|its| is_paired(&its.computer)) {
            // The page says itself that it couldn't be read.
            if !its.needs.is_known {
                continue;
            }
            counts.known_needs += 1;
            let program = PROGRAMS.iter().position(|(.., one)| *one == &*its.sign_in);
            let program = program.expect("one of the two");
            let truth = self.there[&its.computer][program];
            let is_right = match &its.needs.lines[..] {
                // OpenCode has no sign-in line, even while the program is missing.
                [] => truth == IsReady || program == 1,
                [line] => {
                    program == 0
                        && line.says != Says::Ready
                        && number_of(&line.program) == program
                        && self.says(&its.computer, program, &line.says)
                }
                _ => false,
            };
            if !is_right {
                return Err(format!("it's {truth:?}, and the row has {:?}", its.needs));
            }
        }
        if let Some(sheet) = &page.sheet {
            let program = number_of(&sheet.program);
            let truth = self.there[&sheet.computer][program];
            // The page says itself that it couldn't be read.
            let is_not_read = sheet.page == Page::NotReached;
            if !is_not_read && !self.sheet_says(&sheet.computer, program, &sheet.page) {
                return Err(format!(
                    "it's {truth:?}, and the sheet has {:?}",
                    sheet.page
                ));
            }
            if !sheet.is_connected {
                return Err("the computer answers, and the sheet says no".to_owned());
            }
            counts.ready_sheets += usize::from(sheet.page == Page::Ready);
            counts.failed += usize::from(matches!(sheet.page, Page::Failed { .. }));
        }
        Ok(())
    }
}

impl Told {
    fn opens(&mut self, what: &OpenPrograms) {
        self.cards.clear();
        for refused in &what.refused {
            self.hears(refused);
        }
        self.in_sight.clone_from(&what.in_sight);
    }

    fn hears(&mut self, refused: &RefusedMessage) {
        let about = (
            refused.computer.clone(),
            number_of(&Program::named(&refused.harness)),
        );
        self.cards.insert(refused.card.clone(), about);
    }
}

fn refuses(code: &'static str, sample: &Value) -> Said {
    assert_eq!(sample["code"], code, "the sample has another code");
    let message = sample["message"].as_str().map(str::to_owned);
    Said::RefusedWith {
        code,
        detail: None,
        message,
    }
}

#[test]
fn the_programs_keep_every_promise() {
    let counts = Rc::default();
    run(|dice| Computers::new(dice, &counts), 0..1_000);
    let Counts {
        installs,
        declined,
        ready_sheets,
        ready_cards,
        failed,
        known_needs,
    } = *counts.borrow();
    let all = [
        installs,
        declined,
        ready_sheets,
        ready_cards,
        failed,
        known_needs,
    ];
    assert!(
        all.iter().all(|count| *count > 10),
        "all of it has to happen: {counts:?}"
    );
}

// What the toy world doesn't look at: how a tap is sent, and what a refusal means.

fn both() -> Offers {
    Offers::new([(THALAMUS, STATUS), (THALAMUS, INSTALL)], true)
}

/// The sheet about Claude Code on studio, as a core has it.
struct Phone {
    programs: Programs,
    page: Option<ProgramsPage>,
    orders: Vec<Order<OpenPrograms, ProgramsPage>>,
}

impl Phone {
    fn opens(facts: &Arc<Facts>) -> Self {
        let mut phone = Self {
            programs: Programs::new(Random::system()),
            page: None,
            orders: Vec::new(),
        };
        let what = OpenPrograms {
            sheet: Some(("studio".into(), Program::ClaudeCode)),
            ..OpenPrograms::default()
        };
        phone.hears(Event::Opened(7, what), facts);
        phone
    }

    fn hears(&mut self, event: Event<OpenPrograms, OnPrograms>, facts: &Arc<Facts>) {
        let now = Now {
            steady: 1_000,
            real: 1_800_000_000_000,
        };
        for order in self.programs.hears(event, facts, now) {
            match order {
                Order::Shows(7, page) => self.page = Some(page),
                order => self.orders.push(order),
            }
        }
    }

    fn reading(&mut self) -> Number {
        let [Order::Ask { number, .. }] = self.orders[..] else {
            panic!("not one question: {:?}", self.orders);
        };
        self.orders.clear();
        number
    }

    fn sheet(&self) -> (PageId, &Page) {
        let page = self.page.as_ref().expect("an open page");
        let sheet = page.sheet.as_ref().expect("an open sheet");
        (sheet.id, &sheet.page)
    }

    /// The person has pressed "Install".
    fn presses(facts: &Arc<Facts>) -> (Self, Tap) {
        let mut phone = Self::opens(facts);
        let number = phone.reading();
        let body = STATUS_OF_ALL.to_string().into();
        phone.hears(Event::Answered(number, Ok(body)), facts);
        let press = OnPrograms::Press(phone.sheet().0, Button::Install);
        phone.hears(Event::Input(7, press), facts);
        let Some(Order::Tap(tap)) = phone.orders.pop() else {
            panic!("it's asked for");
        };
        assert_eq!(phone.orders, []);
        (phone, tap)
    }
}

fn refused(code: &str, message: &str) -> TapEnd {
    TapEnd::Refused {
        code: code.to_owned(),
        detail: None,
        message: Some(message.to_owned()),
    }
}

/// The computer asks the person before it answers, and its own sentence about a broken copy stands on the sheet.
#[test]
fn an_install_has_time_for_the_check_and_its_refusal_keeps_the_reason() {
    let there = studio(both());
    let (mut phone, tap) = Phone::presses(&there);
    assert_eq!(phone.sheet().1, &Page::Asked);
    assert_eq!((tap.computer, tap.until), (ComputerId(1), None));
    let Change::Call {
        call, lane, check, ..
    } = tap.change
    else {
        panic!("it's a call of its own");
    };
    assert_eq!(check, Some(300_000));
    assert_eq!(call.params, r#"{"harness":"claude-code"}"#);
    assert!(matches!(lane, Lane::InTurn(_)));

    let sample = sample!("v1.6/refusal-harness-broken");
    let text = |member: &str| sample[member].as_str().expect("a text").to_owned();
    let end = refused(&text("code"), &text("message"));
    phone.hears(Event::Tapped(tap.number, end), &there);
    let Page::Refused(Refusal::NamedInSettings { reason }) = phone.sheet().1 else {
        panic!("{:?}", phone.sheet());
    };
    let reason = reason.as_ref().map(|its| its.as_str().to_owned());
    assert_eq!(reason, Some(text("message")));
}

#[test]
fn a_found_pi_reaches_the_card_and_sheet_as_a_set_up_not_an_install() {
    let there = studio(both());
    let mut phone = Phone::opens(&there);
    let number = phone.reading();
    phone.hears(
        Event::Answered(number, Ok(STATUS_OF_ALL.to_string().into())),
        &there,
    );
    let refused = RefusedMessage {
        card: CardId("pi-message".into()),
        computer: "studio".into(),
        program: Some(Program::Pi),
        // The chat runs on another one by now, and what the refusal names counts.
        harness: "opencode2".into(),
        is_broken: false,
    };
    phone.hears(Event::Input(7, OnPrograms::Refused(refused)), &there);
    phone.hears(
        Event::Input(7, OnPrograms::OpenSheet("studio".into(), Program::Pi)),
        &there,
    );
    let number = phone.reading();
    phone.hears(
        Event::Answered(number, Ok(sample!("v1.6/pi-found").to_string().into())),
        &there,
    );
    let page = phone.page.as_ref().unwrap();
    let line = &page.cards[0].card.line;
    let sheet = page.sheet.as_ref().unwrap();
    assert_eq!(
        (line.says.clone(), line.button),
        (Says::Found, Some(OpenWith::SetUp))
    );
    assert_eq!(
        sheet.kind,
        InstallKind::SetUp {
            version: Some("1.11.0".into())
        }
    );
    assert_eq!(line.kind, sheet.kind);
    let press = OnPrograms::Press(sheet.id, Button::SetUp);
    phone.hears(Event::Input(7, press.clone()), &there);
    phone.hears(Event::Input(7, press), &there);
    let [Order::Tap(tap)] = &phone.orders[..] else {
        panic!("expected one tap: {:?}", phone.orders)
    };
    let Change::Call { call, .. } = &tap.change else {
        panic!("expected a call")
    };
    assert_eq!(call.params, r#"{"harness":"pi"}"#);
}

/// A card that couldn't be read is read again when the person wants it, and for nothing else.
#[test]
fn a_card_is_read_again_when_the_person_looks_again() {
    let there = studio(both());
    let mut phone = Phone::opens(&there);
    phone.reading();
    let message = RefusedMessage {
        card: CardId("m".into()),
        computer: "studio".into(),
        program: None,
        harness: "claude-code".into(),
        is_broken: false,
    };
    let what = OpenPrograms {
        in_sight: vec![Shown::Card(message.card.clone())],
        refused: vec![message],
        sheet: None,
    };
    phone.hears(Event::Closed(7), &there);
    phone.orders.clear();
    phone.hears(Event::Opened(7, what), &there);
    let number = phone.reading();
    phone.hears(Event::Answered(number, Err(Failure::Lost)), &there);
    let is_unread = |phone: &Phone| {
        let page = phone.page.as_ref().expect("an open page");
        page.cards[0].card.could_not_be_read
    };
    assert!(is_unread(&phone));
    assert_eq!(
        (&phone.orders[..], phone.programs.wake_at()),
        (&[][..], None)
    );
    phone.hears(Event::Input(7, OnPrograms::LookAgain), &there);
    phone.reading();
    assert!(!is_unread(&phone));
}

/// While the services of a computer start it refuses everything. Only its own list says that a phone may not do this.
#[test]
fn a_computer_forbids_it_only_by_its_own_list() {
    let starting = studio(Offers::default());
    let mut phone = Phone::opens(&starting);
    assert_eq!(
        (phone.sheet().1, &phone.orders[..]),
        (&Page::Looking, &[][..])
    );
    phone.hears(Event::Facts, &studio(Offers::new([], true)));
    let there = Page::NoInstall(NoInstall::There);
    assert_eq!((phone.sheet().1, &phone.orders[..]), (&there, &[][..]));

    let not_exposed = || refused("fed_not_exposed", "");
    for (offers, page) in [
        (Offers::default(), Page::Refused(Refusal::Other)),
        (Offers::new([(THALAMUS, STATUS)], true), there),
    ] {
        let (mut phone, tap) = Phone::presses(&studio(both()));
        phone.hears(Event::Tapped(tap.number, not_exposed()), &studio(offers));
        assert_eq!(phone.sheet().1, &page);
    }
    // The same for a reading.
    let mut phone = Phone::opens(&studio(both()));
    let number = phone.reading();
    let end = Failure::Refused {
        code: "fed_not_exposed".to_owned(),
        detail: None,
        message: None,
    };
    phone.hears(
        Event::Answered(number, Err(end)),
        &studio(Offers::default()),
    );
    assert_eq!(phone.sheet().1, &Page::NotReached);
}
