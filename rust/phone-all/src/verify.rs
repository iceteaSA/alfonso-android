//! Joins [`phone_verify`], "Verify it's you", to the core.
//!
//! It listens to every paired computer all the time while the app is in front, and opens its page by itself when one of them asks. The
//! person's yes is signed with the approval key and goes back as a question, because the computer takes it as one.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_feature::{
    Call, ComputerKey, ComputerName, Event, Facts, Failure, Feature, Key, Millis, Now, Number,
    Numbers, Offer, Order, PageNumber, Random, Sentence, Session, SigningHere, Told, ToldKind,
};
use phone_verify::{
    Action, AnswerEnd, AnswerId, Body, Closed, Event as Its, Said, Sheet, SheetId, SignId,
    StatusEnd, StatusId, Touch, Verify as Rules,
};
use phone_wire::services::CALLOSUM;

const WATCH: &str = "callosum.presence_watch";

/// The presence watch capabilities that a computer announces, as [`phone_verify`] knows them.
const REVIEWS: &str = "presence-review-v1";
const MARKS: &str = "presence-marks-v1";
const WORDS: &str = "presence-words-v1";

/// So long the service may take. The rules give up at the same moment.
const PATIENCE: Millis = 10_000;

/// A watch that has ended is opened again after this time, and after twice as long each further time, up to the longest.
const FIRST_PAUSE: Millis = 1_000;
const LONGEST_PAUSE: Millis = 60_000;
/// One that has stood for so long was fine, and the pauses begin anew.
const WAS_FINE: Millis = 10_000;

type Orders = Vec<Order<OpenVerify, VerifyPage>>;

/// Why the page opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenVerify {
    /// A computer asks.
    ByItself,
    /// The person has tapped "A confirmation is waiting".
    Alert {
        /// The computer that asks.
        computer: ComputerKey,
        /// What it calls the request.
        reference: String,
        /// Until when, by its clock.
        expires_at_ms: Millis,
    },
}

/// What the person does on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnVerify {
    /// A touch on the sheet with this number.
    Touch(SheetId, Touch),
    /// The end of the review on this sheet was on the screen.
    WasRead(SheetId),
}

/// The page. It lies over every other one, and nobody can take a picture of it.
#[derive(Clone, Debug, PartialEq)]
pub struct VerifyPage {
    /// What a computer asks. `None` while the phone looks for the request of a tapped alert, and on the last page.
    pub sheet: Option<Arc<Sheet>>,
    /// The computer that asks.
    pub computer: Option<Arc<ComputerName>>,
    /// What there is to say about the last sheet, or about the alert.
    pub said: Option<LastWord>,
}

/// A sentence that stays for a moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastWord {
    /// Rises with each one, so that the screen says each once.
    pub nth: u64,
    /// The computer that it's about. `None` when it isn't paired any more.
    pub computer: Option<Arc<ComputerName>>,
    /// What.
    pub what: Said,
}

/// Something that the rules have ordered.
#[derive(Clone, Debug, PartialEq)]
enum Ordered {
    Sign(SignId),
    Answer(AnswerId),
    Status(StatusId),
    /// The watch at this computer, with the number that it has for the rules.
    Watch(ComputerKey, u64),
}

/// An answer that nobody has heard of yet.
#[derive(Debug)]
struct Sending {
    /// It mustn't leave later.
    until: Millis,
    /// It's a yes, so it mustn't leave from a phone that was locked meanwhile.
    is_yes: bool,
    was_taken_back: bool,
}

/// A computer, as the rules know it.
#[derive(Debug, Default)]
struct Known {
    session: Option<Session>,
    /// What it announces in this session, in the words of the rules.
    announces: Vec<String>,
    offers: bool,
    signing: Option<SigningHere>,
    clock_ahead: Option<Millis>,
    /// The watch, with the number that it has for the rules.
    watch: Option<(u64, Number)>,
    /// Since when it stands.
    stands: Option<Millis>,
    /// It isn't opened again before this moment.
    again_at: Option<Millis>,
    pause: Millis,
}

/// The rules, and what they needn't know.
#[derive(Default)]
pub struct Verify {
    /// `None` until it's known what the person had closed before the app ended.
    rules: Option<Rules>,
    has_asked: bool,
    numbers: Numbers<Ordered>,
    computers: BTreeMap<ComputerKey, Known>,
    sendings: BTreeMap<Number, Sending>,
    in_front: Option<bool>,
    is_asked_elsewhere: bool,
    is_locked: bool,
    /// The app was in the back since the phone was locked. So when it's in front, somebody has opened the lock.
    was_in_back: bool,
    page: Option<PageNumber>,
    shown: Option<VerifyPage>,
    /// The page was opened by this alert, and the rules haven't heard of it yet.
    alert: Option<OpenVerify>,
    said: Option<LastWord>,
    last_said: u64,
    /// The screens were told to open the page.
    has_called: bool,
    /// The page was closed though a computer still asks, so it opens again. Not at once, because another opening may be the reason.
    calls_again: bool,
    /// The computers that ask the person just now, as the app was told of them last.
    asks: Arc<[ComputerKey]>,
}

/// The same two clocks, in the type of the approvals.
fn clocks(now: Now) -> phone_verify::phone_approval::Now {
    phone_verify::phone_approval::Now {
        steady: now.steady,
        real: now.real,
    }
}

fn closed() -> Key {
    Key::passing("closed")
}

fn read(value: Option<Vec<u8>>) -> Vec<Closed> {
    let value: Option<Vec<(String, Millis)>> =
        value.and_then(|value| serde_json::from_slice(&value).ok());
    let its = value.unwrap_or_default().into_iter();
    its.map(|(id, until)| Closed { id, until }).collect()
}

fn written(closed: &[Closed]) -> Option<Vec<u8>> {
    let its: Vec<_> = closed.iter().map(|one| (&one.id, one.until)).collect();
    serde_json::to_vec(&its).ok().filter(|_| !closed.is_empty())
}

fn is_yes(params: &str) -> bool {
    let params: Option<serde_json::Value> = serde_json::from_str(params).ok();
    params.is_some_and(|params| params.get("signature").is_some())
}

impl Verify {
    fn tells(&mut self, event: Its, facts: &Facts, now: Now, orders: &mut Orders) {
        let Some(rules) = &mut self.rules else { return };
        for action in rules.handle(event, clocks(now)) {
            orders.extend(self.order(action, facts));
        }
    }

    fn order(&mut self, action: Action, facts: &Facts) -> Option<Order<OpenVerify, VerifyPage>> {
        let ask = |number, call: phone_verify::Call| {
            let its = facts.computer_with_key(&call.computer.as_str().into());
            Order::Ask {
                number,
                // One that nobody has: the question ends as lost, like in any session that is over.
                session: its.and_then(|its| its.session).unwrap_or(Session::MAX),
                call: Call {
                    service: call.service,
                    operation: call.operation,
                    params: call.params,
                },
                patience: PATIENCE,
            }
        };
        Some(match action {
            Action::Sign(sign) => Order::Sign {
                number: self.numbers.give(Ordered::Sign(sign.id)),
                bytes: sign.bytes,
                sentence: Sentence::ItsYou,
            },
            Action::EndSign(id) => Order::Forget(self.numbers.take_its(&Ordered::Sign(id))?),
            Action::Send { id, call, until } => {
                let number = self.numbers.give(Ordered::Answer(id));
                let sending = Sending {
                    until,
                    is_yes: is_yes(&call.params),
                    was_taken_back: false,
                };
                self.sendings.insert(number, sending);
                ask(number, call)
            }
            Action::AskStatus(id, call) => ask(self.numbers.give(Ordered::Status(id)), call),
            Action::Remember(its) => Order::Keep {
                key: closed(),
                about: None,
                value: written(&its),
            },
            Action::Say { computer, what } => {
                // Nobody has seen what it's about.
                if self.page.is_none() && !self.has_called {
                    return None;
                }
                self.last_said += 1;
                self.said = Some(LastWord {
                    nth: self.last_said,
                    computer: name(&computer, facts),
                    what,
                });
                return None;
            }
        })
    }

    /// Tells the rules what is new in the facts.
    fn looks_at_the_facts(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        if self.rules.is_none() {
            return;
        }
        if !facts.in_front {
            self.was_in_back = true;
        }
        if self.is_locked && self.was_in_back && facts.in_front {
            self.is_locked = false;
            self.tells(Its::Locked(false), facts, now, orders);
        }
        if self.in_front != Some(facts.in_front) {
            self.in_front = Some(facts.in_front);
            // What was said about opening the page went nowhere.
            self.has_called = false;
            self.tells(Its::InFront(facts.in_front), facts, now, orders);
        }
        if self.is_asked_elsewhere != facts.is_asked_elsewhere {
            self.is_asked_elsewhere = facts.is_asked_elsewhere;
            let its = Its::CheckElsewhere(facts.is_asked_elsewhere);
            self.tells(its, facts, now, orders);
        }
        let is_gone = |key: &ComputerKey| facts.computer_with_key(key).is_none();
        let gone = self.computers.keys().filter(|key| is_gone(key));
        for key in gone.cloned().collect::<Vec<_>>() {
            if let Some((_, number)) = self.computers.remove(&key).and_then(|its| its.watch) {
                self.numbers.take(number);
            }
            let its = Its::Unpaired(key.as_str().to_owned());
            self.tells(its, facts, now, orders);
        }
        for computer in facts.computers.iter() {
            self.looks_at(computer, facts, now, orders);
        }
    }

    fn looks_at(
        &mut self,
        computer: &phone_feature::Computer,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        let key = || computer.key.as_str().to_owned();
        let offers = computer.offers.of(CALLOSUM, WATCH) == Offer::Yes;
        let announces = announced(computer);
        let known = self.computers.entry(computer.key.clone()).or_default();
        let mut news = Vec::new();
        // The app hears of a session first and of what the computer announces in it a moment later. For the rules the session begins with
        // its words, so it's told once more then. No watch is lost by that: the computer offers it only together with these words.
        if known.session != computer.session || known.announces != announces {
            // The old watch has ended with its session.
            if let Some((_, number)) = known.watch.take() {
                self.numbers.take(number);
            }
            *known = Known {
                session: computer.session,
                announces: announces.clone(),
                offers,
                clock_ahead: known.clock_ahead,
                ..Known::default()
            };
            news.push(match computer.session {
                Some(_) => Its::SessionUp {
                    computer: key(),
                    features: announces,
                    offers_watch: offers,
                },
                None => Its::SessionDown(key()),
            });
        }
        if known.offers != offers {
            known.offers = offers;
            news.push(Its::Offers {
                computer: key(),
                watch: offers,
            });
        }
        if computer.session.is_some() && known.signing.as_ref() != Some(&computer.signing) {
            known.signing = Some(computer.signing.clone());
            news.push(Its::Key(key(), computer.signing.clone()));
        }
        if let Some(ahead) = computer.clock_ahead
            && known.clock_ahead != Some(ahead)
        {
            known.clock_ahead = Some(ahead);
            news.push(Its::Clock(key(), ahead));
        }
        for its in news {
            self.tells(its, facts, now, orders);
        }
    }

    /// Opens and closes the watches as the rules want them.
    fn watches(&mut self, now: Now, orders: &mut Orders) {
        let Some(rules) = &self.rules else { return };
        for (key, known) in &mut self.computers {
            let Some(session) = known.session else {
                continue;
            };
            let wanted = rules.watch(key.as_str());
            let is_other = |(open, _): &(u64, Number)| {
                wanted.as_ref().is_none_or(|wanted| wanted.number != *open)
            };
            if let Some((_, number)) = known.watch.take_if(|its| is_other(its)) {
                self.numbers.take(number);
                known.stands = None;
                orders.push(Order::Forget(number));
            }
            if known.again_at.is_some_and(|at| now.steady < at) {
                continue;
            }
            known.again_at = None;
            let Some(wanted) = wanted.filter(|_| known.watch.is_none()) else {
                continue;
            };
            let ordered = Ordered::Watch(key.clone(), wanted.number);
            let number = self.numbers.give(ordered);
            known.watch = Some((wanted.number, number));
            orders.push(Order::Watch {
                number,
                session,
                call: Call {
                    service: CALLOSUM,
                    operation: WATCH,
                    params: wanted.params,
                },
            });
        }
    }

    fn watch_ended(&mut self, key: &ComputerKey, now: Now) {
        let Some(known) = self.computers.get_mut(key) else {
            return;
        };
        known.watch = None;
        let was_fine = (known.stands.take()).is_some_and(|since| now.steady - since >= WAS_FINE);
        known.pause = match was_fine {
            true => FIRST_PAUSE,
            false => (known.pause * 2).clamp(FIRST_PAUSE, LONGEST_PAUSE),
        };
        known.again_at = Some(now.steady.saturating_add(known.pause));
    }

    /// No answer leaves after its time, and no yes from a phone that was locked. What has left already goes on.
    fn takes_back(&mut self, now: Now, orders: &mut Orders) {
        for (number, sending) in &mut self.sendings {
            let is_over = now.steady >= sending.until || (self.is_locked && sending.is_yes);
            if is_over && !std::mem::replace(&mut sending.was_taken_back, true) {
                orders.push(Order::TakeBack(*number));
            }
        }
    }

    /// Every page with a change says that it waits for the person, when that is so.
    fn tells_who_asks(&mut self, orders: &mut Orders) {
        let asking = self.rules.as_ref().map(Rules::asking).unwrap_or_default();
        if !asking
            .iter()
            .copied()
            .eq(self.asks.iter().map(ComputerKey::as_str))
        {
            self.asks = asking.into_iter().map(ComputerKey::from).collect();
            orders.push(Order::Tells(Told::Asks(self.asks.clone())));
        }
    }

    /// The page behind everything else: what it shows, whether it's over, and whether it has to open.
    fn shows(&mut self, facts: &Facts, orders: &mut Orders) {
        let sheet = self.rules.as_ref().and_then(|rules| {
            rules.sheet_with_words(facts.language, |key| {
                facts
                    .computer_with_key(&key.into())
                    .map(|its| its.name.name.as_ref())
            })
        });
        let is_looking = match &self.rules {
            Some(rules) => rules.looks_for_an_alert() || self.alert.is_some(),
            None => true,
        };
        let Some(number) = self.page else {
            if sheet.is_none() {
                (self.has_called, self.calls_again) = (false, false);
            } else if !self.has_called && !self.calls_again {
                self.has_called = true;
                orders.push(Order::Calls(OpenVerify::ByItself));
            }
            return;
        };
        let page = VerifyPage {
            computer: sheet.as_ref().and_then(|its| name(&its.computer, facts)),
            sheet: sheet.map(Arc::new),
            said: self.said.clone(),
        };
        if page.sheet.is_none() && !is_looking {
            (self.page, self.shown) = (None, None);
            let last = self.said.take().map(|_| page);
            orders.push(Order::Ends(number, last));
        } else if self.shown.as_ref() != Some(&page) {
            self.shown = Some(page.clone());
            orders.push(Order::Shows(number, page));
        }
    }

    fn opened(&mut self, page: PageNumber, open: OpenVerify) {
        (self.page, self.shown) = (Some(page), None);
        (self.has_called, self.calls_again) = (false, false);
        if open != OpenVerify::ByItself {
            (self.alert, self.said) = (Some(open), None);
        }
    }

    /// Said behind everything else that is new: an alert counts only while the app is in front.
    fn looks_for_the_alert(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        if self.rules.is_none() || !facts.in_front {
            return;
        }
        if let Some(OpenVerify::Alert {
            computer,
            reference,
            expires_at_ms,
        }) = self.alert.take()
        {
            let its = Its::AlertTapped {
                computer: computer.as_str().to_owned(),
                reference,
                expires_at_ms,
            };
            self.tells(its, facts, now, orders);
        }
    }

    fn ended(&mut self, number: Number, result: Result<Vec<u8>, Failure>) -> Option<Its> {
        self.sendings.remove(&number);
        Some(match self.numbers.take(number)? {
            Ordered::Answer(id) => {
                let end = match result {
                    Ok(body) => AnswerEnd::Replied(Body(body)),
                    Err(Failure::Refused { code, detail, .. }) => {
                        AnswerEnd::Refused { code, detail }
                    }
                    Err(Failure::NotSent) => AnswerEnd::NotSent,
                    Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_)) => {
                        AnswerEnd::NotKnown
                    }
                };
                Its::Answered(id, end)
            }
            Ordered::Status(id) => {
                let end = result.map_or(StatusEnd::NoAnswer, |body| StatusEnd::Replied(Body(body)));
                Its::Status(id, end)
            }
            Ordered::Sign(_) | Ordered::Watch(..) => return None,
        })
    }
}

/// What the hello of this session says, in the words of the rules.
fn announced(computer: &phone_feature::Computer) -> Vec<String> {
    let words = [
        (computer.reviews_presence, REVIEWS),
        (computer.marks_presence, MARKS),
        (computer.words_presence, WORDS),
    ];
    let its = words.into_iter().filter(|(is_there, _)| *is_there);
    its.map(|(_, word)| word.to_owned()).collect()
}

fn name(computer: &str, facts: &Facts) -> Option<Arc<ComputerName>> {
    let its = facts.computer_with_key(&computer.into())?;
    Some(its.name.clone())
}

impl Feature for Verify {
    const NAME: &'static str = "verify";
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    // What the person has closed in the last five minutes, each with 90 bytes. Without it they would see it once more.
    const KEEPS: usize = 8_192;
    const TELLS: &'static [ToldKind] = &[ToldKind::Asks];
    const ALWAYS: Option<(&'static str, &'static str)> = Some((CALLOSUM, WATCH));
    type Open = OpenVerify;
    type Input = OnVerify;
    type Page = VerifyPage;

    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(
        &mut self,
        event: Event<OpenVerify, OnVerify>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut orders = Vec::new();
        if !std::mem::replace(&mut self.has_asked, true) {
            orders.push(Order::Find(closed()));
        }
        let its = match event {
            Event::Facts => None,
            Event::Found(_, value) => {
                if self.rules.is_none() {
                    self.rules = Some(Rules::new(read(value.value()), clocks(now)));
                }
                Some(Its::Locked(self.is_locked))
            }
            Event::Opened(page, open) => {
                self.opened(page, open);
                None
            }
            Event::Closed(page) => {
                // It has no way out but an answer or "Close", and the rules know of neither.
                if self.page == Some(page) {
                    (self.page, self.shown) = (None, None);
                    (self.alert, self.said) = (None, None);
                    self.calls_again = true;
                }
                None
            }
            Event::Input(_, OnVerify::Touch(sheet, touch)) => Some(Its::Tap(sheet, touch)),
            Event::Input(_, OnVerify::WasRead(sheet)) => Some(Its::WasRead(sheet)),
            Event::Answered(number, result) => self.ended(number, result),
            Event::Signed(number, end) => match self.numbers.take(number) {
                Some(Ordered::Sign(id)) => Some(Its::Signed(id, end)),
                _ => None,
            },
            Event::WatchStands(number) => match self.numbers.get(number) {
                Some(Ordered::Watch(key, watch)) => {
                    if let Some(known) = self.computers.get_mut(key) {
                        known.stands = Some(now.steady);
                    }
                    Some(Its::WatchOpened(key.as_str().to_owned(), *watch))
                }
                _ => None,
            },
            Event::Frame(number, body) => match self.numbers.get(number) {
                Some(Ordered::Watch(key, watch)) => {
                    let body = Body(body);
                    Some(Its::Notice(key.as_str().to_owned(), *watch, body))
                }
                _ => None,
            },
            Event::WatchEnded(number, _) => match self.numbers.take(number) {
                Some(Ordered::Watch(key, watch)) => {
                    self.watch_ended(&key, now);
                    Some(Its::WatchEnded(key.as_str().to_owned(), watch))
                }
                _ => None,
            },
            Event::Locked => {
                self.is_locked = true;
                self.was_in_back = !facts.in_front;
                Some(Its::Locked(true))
            }
            Event::Wakes => {
                self.calls_again = false;
                Some(Its::Tick)
            }
            Event::Checked(..)
            | Event::Android(..)
            | Event::Fetched(..)
            | Event::Tapped(..)
            | Event::Registered(..)
            | Event::DepositKey(..) => None,
        };
        // An event comes with the newest facts, so what it's about is known by then.
        self.looks_at_the_facts(facts, now, &mut orders);
        self.looks_for_the_alert(facts, now, &mut orders);
        if let Some(its) = its {
            self.tells(its, facts, now, &mut orders);
        }
        self.watches(now, &mut orders);
        self.takes_back(now, &mut orders);
        self.tells_who_asks(&mut orders);
        self.shows(facts, &mut orders);
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        let rules = self.rules.as_ref()?.wake_at();
        let watches = self.computers.values().filter_map(|its| its.again_at);
        let sendings = self.sendings.values();
        let sendings = sendings.filter(|its| !its.was_taken_back);
        let at_once = self.calls_again.then_some(Millis::MIN);
        rules
            .into_iter()
            .chain(watches)
            .chain(sendings.map(|its| its.until))
            .chain(at_once)
            .min()
    }
}
