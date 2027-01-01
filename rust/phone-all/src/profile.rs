//! Joins [`phone_profile`] to the core: what every Fonso knows about the person, one profile for all of their computers.
//!
//! **Without the page the computers are asked for one thing:** the profile, once at each start and when the person comes back after an hour.
//! How technical they are decides what the whole app shows. The rest is read only while the page is open. The rules live as long as the
//! app, because a save can outlive its page. So whenever nothing has to be read they are told that no computer has a session, and then
//! they ask nobody.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_feature::{
    Call, Change, Computer, Event, Facts, Failure, Feature, Key, Lane, Millis, Now, Numbers, Offer,
    Order, PageNumber, Patience, Random, Tap, TapEnd, Technical, Told, ToldKind,
};
use phone_profile::{
    AskId, Came, Change as Wish, Computer as Paired, End, Event as Its, Known, Order as Does, Page,
    Profile as Rules, Question, SaveId, Session,
};
use phone_wire::services::ENTORHINAL;

const SET: &str = "user.set";

/// What was read is still good for the whole app when the person comes back within this time.
const IS_FRESH: Millis = 3_600_000;

/// The pause before a computer that has brought nothing is asked again. Each further one is twice as long, as often as `DOUBLED` says: a
/// computer can refuse for hours.
const PAUSE: Millis = 5_000;
const DOUBLED: u32 = 5;

type Orders = Vec<Order<OpenProfile, ProfilePage>>;

/// What a number of ours stands for. The ids are the crate's own.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ordered {
    Reading(AskId),
    Save(SaveId),
}

/// Opens the page "Personalization".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenProfile {
    /// With the list "What you know" over it.
    pub shows_known: bool,
}

/// What the person does on the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnProfile {
    /// They have opened the list "What you know", or left it.
    ShowsKnown(bool),
    /// They have tapped "Save" on a sheet. The page names the save from then on, see [`Page::saving`] and [`Page::saved`].
    Save(Wish),
}

/// The page "Personalization".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfilePage {
    /// The page itself.
    pub its: Arc<Page>,
    /// The list "What you know", while it's shown.
    pub known: Option<Arc<Known>>,
}

/// A question that is out.
#[derive(Clone, Copy, Debug)]
struct Out {
    question: Question,
    since: Millis,
}

/// The rules, and what they needn't know: numbers, the computers as the core has them, and whether the page is open.
#[derive(Debug)]
pub struct Profile {
    rules: Rules,
    random: Random,
    /// What was kept has been asked for, and has come.
    has_asked: bool,
    has_begun: bool,
    numbers: Numbers<Ordered>,
    out: BTreeMap<AskId, Out>,
    /// For the profile, and for the workspaces and projects.
    patience: [Patience; 2],
    page: Option<(PageNumber, OpenProfile)>,
    /// When what is missing is asked for again, and how often that was in vain.
    again_at: Option<Millis>,
    in_vain: u32,
    /// The computers as the rules were told of them last.
    told: Option<Vec<Paired>>,
    /// The profile has to be read for the whole app, although the page isn't open.
    reads_alone: bool,
    /// When a computer has said the profile last.
    read_at: Option<Millis>,
    /// How technical the person is, as the app was told last.
    level: Option<Technical>,
    was_in_front: bool,
    shown: Option<ProfilePage>,
    /// Something has happened that can have changed the page.
    is_news: bool,
}

/// Where the last profile is kept. **It can go at any time,** and then the next answer brings it back. It's about the person and not about
/// a computer, so the rules themselves say when it has to go.
fn kept() -> Key {
    Key::passing("profile")
}

/// What the rules hear of a computer. Without `is_asked` they mustn't ask it anything just now.
fn told_of(computer: &Computer, is_asked: bool) -> Paired {
    let offers = |operation| computer.offers.of(ENTORHINAL, operation) == Offer::Yes;
    let session = computer.session.filter(|_| is_asked);
    let session = session.map(|number| Session {
        number,
        reads: offers(Question::Profile.operation()),
        saves: offers(SET),
        lists: offers(Question::Places.operation()),
    });
    let key = computer.key.clone();
    Paired { key, session }
}

impl Profile {
    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its<'_>, facts: &Facts, now: Now) -> Orders {
        self.is_news = true;
        let does = self.rules.handle(event).into_iter();
        does.filter_map(|its| self.order(its, facts, now)).collect()
    }

    /// The rules know these facts, see [`looks_around`](Self::looks_around). So a computer that they name is there, and has a session
    /// when they ask it something.
    fn order(
        &mut self,
        its: Does,
        facts: &Facts,
        now: Now,
    ) -> Option<Order<OpenProfile, ProfilePage>> {
        Some(match its {
            Does::Ask {
                id,
                computer,
                question,
                params,
            } => {
                let session = facts.computer_with_key(&computer)?.session?;
                let since = now.steady;
                self.out.insert(id, Out { question, since });
                Order::Ask {
                    number: self.numbers.give(Ordered::Reading(id)),
                    session,
                    call: Call {
                        service: ENTORHINAL,
                        operation: question.operation(),
                        params,
                    },
                    patience: self.patience(question).millis(),
                }
            }
            Does::Save(call) => Order::Tap(Tap {
                computer: facts.computer_with_key(&call.computer)?.id,
                number: self.numbers.give(Ordered::Save(call.id)),
                change: Change::Call {
                    expects: &[],
                    call: Call {
                        service: ENTORHINAL,
                        operation: SET,
                        params: call.params,
                    },
                    // For each line the last change wins.
                    lane: Lane::InTurn("profile".to_owned()),
                    check: None,
                },
                until: None,
            }),
            Does::Keep(value) => Order::Keep {
                key: kept(),
                about: None,
                value,
            },
        })
    }

    fn patience(&mut self, question: Question) -> &mut Patience {
        match question {
            Question::Profile => &mut self.patience[0],
            Question::Places => &mut self.patience[1],
        }
    }

    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Facts, now: Now) -> Orders {
        let mut orders = Vec::new();
        let comes_to_front = facts.in_front && !self.was_in_front;
        self.was_in_front = facts.in_front;
        if !self.has_begun {
            // Without a computer the rules would forget a profile that hasn't come from the storage yet.
            return orders;
        }
        let is_open = self.page.is_some();
        let is_old = (self.read_at).is_none_or(|at| now.steady.saturating_sub(at) >= IS_FRESH);
        if comes_to_front && !is_open && is_old {
            self.reads_alone = true;
            // Before the rules hear of new sessions, or they would read twice.
            orders.extend(self.tells(Its::Look, facts, now));
        }
        // A question that is out may end behind the person's back.
        let is_asked = is_open || (self.reads_alone && (facts.in_front || !self.out.is_empty()));
        let computers = facts.computers.iter().map(|its| told_of(its, is_asked));
        let computers: Vec<Paired> = computers.collect();
        if self.told.as_ref() != Some(&computers) {
            self.told = Some(computers.clone());
            orders.extend(self.tells(Its::Computers(computers), facts, now));
        }
        if comes_to_front && is_open {
            orders.extend(self.tells(Its::Look, facts, now));
        }
        orders
    }

    /// The page is open, and what was kept is there. **The rules hear of the sessions last.** So they ask once and not once for each thing
    /// that they hear.
    fn begins_a_visit(&mut self, facts: &Facts, now: Now) -> Orders {
        let Some((_, open)) = self.page.filter(|_| self.has_begun) else {
            return Vec::new();
        };
        let mut orders = self.tells(Its::ListShown(open.shows_known), facts, now);
        orders.extend(self.tells(Its::Look, facts, now));
        orders.extend(self.looks_around(facts, now));
        orders
    }

    /// The rules wait for one end of each question, and nobody else ends one that is forgotten. They know of no session any more, so
    /// they don't ask the next computer in place of the last one.
    fn ends_the_visit(&mut self, facts: &Facts, now: Now) -> Orders {
        let mut orders = self.looks_around(facts, now);
        orders.extend(self.tells(Its::ListShown(false), facts, now));
        for (id, _) in std::mem::take(&mut self.out) {
            let number = self.numbers.take_its(&Ordered::Reading(id));
            orders.extend(number.map(Order::Forget));
            orders.extend(self.tells(Its::Heard(id, Came::Nothing), facts, now));
        }
        orders
    }

    /// A question for the profile has got an answer. If it was one, nothing has to be read any more for the whole app.
    fn has_heard_the_profile(&mut self, now: Now) {
        let is_out = |its: &Out| its.question == Question::Profile;
        if !self.out.values().any(is_out) && !self.rules.wants_again() {
            (self.reads_alone, self.read_at) = (false, Some(now.steady));
        }
    }

    /// Tells the whole app how technical the person is, as soon as it's something else.
    fn tells_the_level(&mut self, orders: &mut Orders) {
        let level = self.rules.technical().map(|level| match level {
            phone_profile::Technical::Everyday => Technical::Everyday,
            phone_profile::Technical::ComputerSavvy => Technical::ComputerSavvy,
            phone_profile::Technical::Hacker => Technical::Hacker,
        });
        if self.level != level {
            self.level = level;
            orders.push(Order::Tells(Told::Technical(level)));
        }
    }

    /// Names the moment at which the rules hear that they may ask again, if they want to and somebody looks.
    fn rests(&mut self, now: Now) {
        if self.page.is_none() || !self.rules.wants_again() {
            self.again_at = None;
            if self.out.is_empty() {
                self.in_vain = 0;
            }
        } else if self.again_at.is_none() {
            self.again_at = Some(now.steady + (PAUSE << self.in_vain.min(DOUBLED)));
            self.in_vain += 1;
        }
    }

    /// The page goes behind everything else, whole, and only when it's another one.
    fn with_the_page(&mut self, mut orders: Orders) -> Orders {
        let Some((number, open)) = self.page.filter(|_| self.is_news) else {
            return orders;
        };
        self.is_news = false;
        let known = open.shows_known.then(|| Arc::new(self.rules.known()));
        let its = Arc::new(self.rules.page());
        let page = ProfilePage { its, known };
        if self.shown.as_ref() != Some(&page) {
            orders.push(Order::Shows(number, page.clone()));
            self.shown = Some(page);
        }
        orders
    }
}

impl Feature for Profile {
    const NAME: &'static str = "profile";
    const CHANGES: &'static [(&'static str, &'static str)] = &[(ENTORHINAL, SET)];
    const TELLS: &'static [ToldKind] = &[ToldKind::Technical];
    // What somebody knows has up to 300 characters in each workspace and project, so this is enough for more than a hundred of the
    // longest.
    const KEEPS: usize = 256 * 1_024;
    type Open = OpenProfile;
    type Input = OnProfile;
    type Page = ProfilePage;

    /// `random` is for the saves: a computer does nothing for a number that it has seen before.
    fn new(random: Random) -> Self {
        Self {
            rules: Rules::new(None),
            random,
            has_asked: false,
            has_begun: false,
            numbers: Numbers::default(),
            out: BTreeMap::new(),
            patience: Default::default(),
            page: None,
            again_at: None,
            in_vain: 0,
            told: None,
            reads_alone: true,
            read_at: None,
            level: None,
            was_in_front: false,
            shown: None,
            is_news: false,
        }
    }

    fn hears(
        &mut self,
        event: Event<OpenProfile, OnProfile>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut orders = Vec::new();
        if !self.has_asked {
            // Also without a page: when no computer is paired any more, what was kept has to go.
            self.has_asked = true;
            orders.push(Order::Find(kept()));
        }
        // The orders of the sessions stand first, so that nothing is asked in one that is over.
        orders.extend(self.looks_around(facts, now));
        match event {
            Event::Opened(number, open) => {
                self.page = Some((number, open));
                // The visit reads the profile.
                self.reads_alone = false;
                (self.shown, self.is_news) = (None, true);
                orders.extend(self.begins_a_visit(facts, now));
            }
            Event::Closed(_) => {
                self.page = None;
                orders.extend(self.ends_the_visit(facts, now));
                if self.read_at.is_none() {
                    // The visit was too short for it.
                    self.reads_alone = true;
                    orders.extend(self.looks_around(facts, now));
                }
            }
            Event::Input(_, OnProfile::ShowsKnown(is_shown)) => {
                if let Some((_, open)) = &mut self.page {
                    open.shows_known = is_shown;
                }
                orders.extend(self.tells(Its::ListShown(is_shown), facts, now));
            }
            Event::Input(_, OnProfile::Save(wish)) => {
                let id = SaveId(u64::from_be_bytes(self.random.bytes()));
                orders.extend(self.tells(Its::Save(id, wish), facts, now));
            }
            Event::Found(_, value) => {
                self.has_begun = true;
                self.rules = Rules::new(value.value().as_deref());
                self.is_news = true;
                orders.extend(self.begins_a_visit(facts, now));
                if self.page.is_none() {
                    orders.extend(self.tells(Its::Look, facts, now));
                }
                orders.extend(self.looks_around(facts, now));
            }
            Event::Answered(number, result) => {
                if let Some(Ordered::Reading(id)) = self.numbers.take(number) {
                    let out = self.out.remove(&id);
                    if let Some(Out { question, since }) = out {
                        let patience = self.patience(question);
                        match &result {
                            Ok(_) | Err(Failure::Refused { .. }) => {
                                patience.learn(since, now.steady);
                            }
                            Err(Failure::TooSlow) => patience.was_too_short(),
                            Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {}
                        }
                    }
                    let came = result.as_deref().map_or(Came::Nothing, Came::Answer);
                    orders.extend(self.tells(Its::Heard(id, came), facts, now));
                    if result.is_ok() && out.is_some_and(|its| its.question == Question::Profile) {
                        self.has_heard_the_profile(now);
                    }
                }
            }
            Event::Tapped(number, end) => {
                if let Some(Ordered::Save(id)) = self.numbers.take(number) {
                    let end = match &end {
                        TapEnd::Done(body) => End::Answer(body),
                        TapEnd::Refused { code, .. } => End::Refused(code),
                        TapEnd::NotSent | TapEnd::NotStored { .. } => End::NotSent,
                        TapEnd::MayHaveRun => End::NotKnown,
                    };
                    orders.extend(self.tells(Its::Ended(id, end), facts, now));
                }
            }
            Event::Wakes => {
                if self.again_at.take_if(|at| *at <= now.steady).is_some() {
                    orders.extend(self.tells(Its::Again, facts, now));
                }
            }
            // The rules have seen the facts already. What the person types stays in its sheet until they save it.
            Event::Facts
            | Event::Locked
            | Event::WatchStands(_)
            | Event::Frame(..)
            | Event::WatchEnded(..)
            | Event::Signed(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Said(..)
            | Event::Fetched(..) => {}
        }
        self.tells_the_level(&mut orders);
        self.rests(now);
        self.with_the_page(orders)
    }

    fn wake_at(&self) -> Option<Millis> {
        self.again_at
    }
}
