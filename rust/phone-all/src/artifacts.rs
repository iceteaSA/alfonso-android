//! Joins [`phone_artifacts`], what a Fonso and the person have made together, to the core.
//!
//! The page belongs to a tab on the page of a Fonso, so the screen opens it together with that page and says whether the tab is in front.

use std::sync::Arc;

use phone_artifacts::{
    Artifacts as Rules, Came, Event as Its, Number as Asked, OnTheScreen, Order as Does, ROOM,
    Standing, Whereabouts,
};
use phone_feature::{
    Call, Computer, Event, Facts, Failure, Feature, FonsoId, Key, Millis, Now, Numbers, Offer,
    OpenReview, Order, PageNumber, QuestionId, Random, Reach,
};
use phone_wire::services::PREFRONTAL;

pub use phone_artifacts::Opens as ArtifactOpens;

/// The page: finished rows, and what stands beside them.
pub type ArtifactsPage = phone_artifacts::Page;

type Orders = Vec<Order<OpenArtifacts, ArtifactsPage>>;

/// Under this key it's kept what the person has seen.
const SEEN: &str = "seen";
/// Opened attachment identities are kept apart from answer timestamps.
const DOCUMENTS: &str = "opened-documents";

/// Opens the tab, together with the page of the Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenArtifacts {
    /// Whose artifacts.
    pub fonso: FonsoId,
    /// The tab is in front from the beginning. Until it is, nothing is read, and the page only says whether the tab is there.
    pub is_in_front: bool,
}

/// What the person does there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnArtifacts {
    /// The tab is in front, or another one is. Also when something else lies over the page of the Fonso, and when that is gone again.
    InFront(bool),
    /// "Show older artifacts".
    Older,
    /// "Try again".
    TryAgain,
}

/// The rules, and what they needn't know.
#[derive(Debug, Default)]
pub struct Artifacts {
    rules: Rules,
    numbers: Numbers<Asked>,
    page: Option<(PageNumber, OpenArtifacts)>,
    /// What was kept was asked for.
    has_asked: bool,
    // What the rules were told last.
    seen: Option<OpenReview>,
    question_review: Option<phone_views::ReadReview>,
    open_document: Option<phone_views::ReadDocument>,
    sent_seen: Option<Arc<phone_views::ReviewSeen>>,
    is_shown: bool,
    at: Option<Whereabouts>,
    questions: Option<Vec<QuestionId>>,
    shown: Option<ArtifactsPage>,
}

fn standing_of(computer: &Computer) -> Standing {
    let Some(session) = computer.session else {
        return match computer.reach {
            Reach::Connecting { .. } | Reach::Answering | Reach::Updating => Standing::Coming,
            Reach::Silent { .. }
            | Reach::Refused { .. }
            | Reach::NotPaired { .. }
            | Reach::TooOld { .. } => Standing::Silent,
        };
    };
    let offers = [phone_artifacts::REVIEWS, phone_artifacts::ARTIFACTS];
    let offers = offers.map(|operation| computer.offers.of(PREFRONTAL, operation));
    let offers = match offers {
        [Offer::Yes, Offer::Yes] => Some(true),
        [Offer::No, _] | [_, Offer::No] => Some(false),
        _ => None,
    };
    Standing::Here { session, offers }
}

impl Artifacts {
    fn tells(&mut self, event: Its, facts: &Facts, now: Now) -> Orders {
        let mut orders = Vec::new();
        for order in self.rules.handle(event, now.steady) {
            let order = match order {
                Does::Ask {
                    number,
                    operation,
                    params,
                    patience,
                } => {
                    let computer = self.rules.computer();
                    let computer = computer.and_then(|key| facts.computer_with_key(key));
                    // They ask only in a session, and it's the one that they were told of just now.
                    let Some(session) = computer.and_then(|its| its.session) else {
                        continue;
                    };
                    Order::Ask {
                        number: self.numbers.give(number),
                        session,
                        call: Call {
                            service: PREFRONTAL,
                            operation,
                            params,
                        },
                        patience,
                    }
                }
                Does::Forget(number) => match self.numbers.take_its(&number) {
                    Some(number) => Order::Forget(number),
                    None => continue,
                },
                Does::Keep(value) => Order::Keep {
                    key: Key::lasting(SEEN),
                    // A review goes along with its Fonso, so what was seen of it doesn't go with a computer.
                    about: None,
                    value: Some(value),
                },
                Does::KeepDocuments(value) => Order::Keep {
                    key: Key::lasting(DOCUMENTS),
                    about: None,
                    value: Some(value),
                },
            };
            orders.push(order);
        }
        orders
    }

    /// Where the Fonso of the page is.
    fn whereabouts(&self, fonso: &FonsoId, facts: &Facts) -> Whereabouts {
        let on = facts.fonso(fonso).and_then(|its| facts.computer(its.on?));
        if let Some(computer) = on {
            return Whereabouts::At {
                computer: computer.key.clone(),
                standing: standing_of(computer),
            };
        }
        match self.rules.computer() {
            Some(before) if facts.computer_with_key(before).is_none() => Whereabouts::Unpaired,
            _ => Whereabouts::NotKnown,
        }
    }

    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Facts, now: Now) -> Orders {
        let mut orders = Vec::new();
        if !std::mem::replace(&mut self.has_asked, true) {
            orders.push(Order::Find(Key::lasting(SEEN)));
            orders.push(Order::Find(Key::lasting(DOCUMENTS)));
        }
        if self.seen != facts.open_review {
            self.seen.clone_from(&facts.open_review);
            if let Some(open) = &facts.open_review {
                let sees = Its::Sees(OnTheScreen {
                    fonso: open.fonso.clone(),
                    review: (&*open.review).into(),
                    answered_at: open.answered_at,
                });
                orders.extend(self.tells(sees, facts, now));
            }
        }
        if self.question_review != facts.question_review {
            self.question_review.clone_from(&facts.question_review);
            if let Some(open) = &facts.question_review {
                orders.extend(self.tells(
                    Its::Sees(OnTheScreen {
                        fonso: open.fonso.clone(),
                        review: open.review.as_str().into(),
                        answered_at: Some(open.answered_at),
                    }),
                    facts,
                    now,
                ));
            }
        }
        if self.open_document != facts.open_question_document {
            self.open_document.clone_from(&facts.open_question_document);
            if let Some(open) = &facts.open_question_document {
                orders.extend(self.tells(Its::OpensDocument(open.clone()), facts, now));
            }
        }
        let Some((_, open)) = self.page.clone() else {
            return orders;
        };
        let at = self.whereabouts(&open.fonso, facts);
        if self.at.as_ref() != Some(&at) {
            self.at = Some(at.clone());
            orders.extend(self.tells(Its::Is(at), facts, now));
        }
        let its_own = facts.questions.iter().filter(|its| its.0 == open.fonso);
        let is_same = (self.questions.as_ref())
            .is_some_and(|known| known.iter().eq(its_own.clone().map(|its| &its.1)));
        if !is_same {
            let questions: Vec<_> = its_own.map(|its| its.1.clone()).collect();
            self.questions = Some(questions.clone());
            orders.extend(self.tells(Its::Questions(questions), facts, now));
        }
        let is_shown = open.is_in_front && facts.in_front;
        if self.is_shown != is_shown {
            self.is_shown = is_shown;
            orders.extend(self.tells(Its::Shown(is_shown), facts, now));
        }
        orders
    }

    /// The page goes behind everything else, and only when it's another one.
    fn with_the_page(&mut self, mut orders: Orders) -> Orders {
        if let Some((number, _)) = &self.page
            && self.shown.as_ref() != self.rules.page()
            && let Some(page) = self.rules.page()
        {
            self.shown = Some(page.clone());
            orders.push(Order::Shows(*number, page.clone()));
        }
        orders
    }
}

impl Feature for Artifacts {
    const NAME: &'static str = "artifacts";
    // It only reads.
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    // What was read is read again when the person comes back.
    const KEEPS: usize = 0;
    const LASTS: usize = 2 * ROOM + SEEN.len() + DOCUMENTS.len();
    type Open = OpenArtifacts;
    type Input = OnArtifacts;
    type Page = ArtifactsPage;

    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(
        &mut self,
        event: Event<OpenArtifacts, OnArtifacts>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut orders = Vec::new();
        let its = match event {
            Event::Opened(number, open) => {
                let fonso = open.fonso.clone();
                self.page = Some((number, open));
                (self.at, self.questions, self.is_shown) = (None, None, false);
                self.shown = None;
                orders.extend(self.tells(Its::Opened(fonso), facts, now));
                None
            }
            Event::Closed(_) => {
                self.page = None;
                Some(Its::Closed)
            }
            Event::Input(_, OnArtifacts::InFront(is_in_front)) => {
                if let Some((_, open)) = &mut self.page {
                    open.is_in_front = is_in_front;
                }
                None
            }
            Event::Input(_, OnArtifacts::Older) => Some(Its::Older),
            Event::Input(_, OnArtifacts::TryAgain) => Some(Its::TryAgain),
            Event::Answered(number, result) => {
                let came = match result {
                    Ok(body) => Came::Body(body),
                    Err(Failure::Refused { code, .. }) => Came::Refused(code),
                    Err(Failure::TooSlow) => Came::TooSlow,
                    Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => Came::Lost,
                };
                (self.numbers.take(number)).map(|number| Its::Answered(number, came))
            }
            Event::Found(key, found) if key == Key::lasting(SEEN) => Some(Its::Kept(found.value())),
            Event::Found(key, found) if key == Key::lasting(DOCUMENTS) => {
                Some(Its::DocumentsKept(found.value()))
            }
            Event::Wakes => Some(Its::Tick),
            // It orders none of these, and nothing on the page is secret.
            Event::Facts
            | Event::Found(..)
            | Event::Locked
            | Event::Frame(..)
            | Event::WatchStands(_)
            | Event::WatchEnded(..)
            | Event::Tapped(..)
            | Event::Signed(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Said(..)
            | Event::Fetched(..) => None,
        };
        orders.extend(self.looks_around(facts, now));
        if let Some(its) = its {
            orders.extend(self.tells(its, facts, now));
        }
        if let Some(seen) = self.rules.review_seen()
            && self
                .sent_seen
                .as_ref()
                .is_none_or(|old| !Arc::ptr_eq(old, seen))
        {
            self.sent_seen = Some(seen.clone());
            orders.push(Order::ReviewSeen(seen.clone()));
        }
        self.with_the_page(orders)
    }

    fn listed_artifact_is_page(
        &self,
        computer: &phone_feature::ComputerKey,
        id: &str,
    ) -> Option<bool> {
        self.rules.listed_artifact_is_page(computer, id)
    }

    fn wake_at(&self) -> Option<Millis> {
        self.rules.wake_at()
    }
}
