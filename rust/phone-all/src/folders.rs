//! Joins [`phone_folders`] to the core: which folders of a computer Fonsos may work in, and approving one.
//!
//! The rules live as long as the app, because an approval can outlive its page: the computer asks the person for a check before it
//! answers.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_feature::{
    Call, Change, Computer, ComputerKey, ComputerName, Event, Facts, Failure, Feature,
    LONGEST_CHECK, Lane, Millis, Now, Numbers, Offer, Order, PageNumber, Patience, Random, Tap,
    TapEnd,
};
use phone_folders::{
    AskId, CallId, Came, Computer as Told, End, Event as Its, Folders as Rules, Order as Does,
    Page, RowKey, Session, SheetId,
};
use phone_wire::services::ENTORHINAL;

const LIST: &str = "enumerate";
const APPROVE_PROJECT: &str = "approve_root_confirmed";
const APPROVE_WORKSPACE: &str = "approve_workspace_root_confirmed";

type Orders = Vec<Order<ComputerKey, FoldersPage>>;

/// What a number of ours stands for. The ids are the crate's own.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ordered {
    List(AskId),
    Approval(CallId),
}

/// What the person does on the page.
#[derive(Clone, Debug, PartialEq)]
pub enum OnFolders {
    /// They want the list once more: "Try again".
    Look,
    /// They have tapped "Approve…" on this row, and a sheet opens.
    Press(RowKey),
    /// They say yes on this sheet.
    Approve(SheetId),
    /// They have closed the sheet.
    Dismiss,
}

/// The page "Projects and workspaces" of one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldersPage {
    /// The computer, as the person calls it. The sheet names it, too: a yes is for a folder on this computer.
    pub on: Arc<ComputerName>,
    /// The services of the computer are still starting. "Not offered" anywhere on the page only means "not yet" then. **So the screen shows
    /// the skeleton of the page for what isn't offered, and never says that the computer is too old.**
    pub is_starting: bool,
    /// Everything else.
    pub its: Arc<Page>,
}

/// The rules, and what they needn't know: numbers, the computers as the core has them, and which page is open.
#[derive(Debug, Default)]
pub struct Folders {
    rules: Rules,
    numbers: Numbers<Ordered>,
    /// The questions that are out, and since when.
    out: BTreeMap<AskId, Millis>,
    patience: Patience,
    page: Option<(PageNumber, ComputerKey)>,
    /// The computers as the rules were told of them last.
    told: Vec<Told>,
    was_in_front: bool,
    /// What stands around the rules' own page.
    around: Option<(Arc<ComputerName>, bool)>,
    shown: Option<FoldersPage>,
    /// Something has happened that can have changed the page.
    is_news: bool,
}

fn told_of(computer: &Computer) -> Told {
    let offers = |operation| computer.offers.of(ENTORHINAL, operation) == Offer::Yes;
    let session = computer.session.map(|number| Session {
        number,
        lists: offers(LIST),
        approves_projects: offers(APPROVE_PROJECT),
        approves_workspaces: offers(APPROVE_WORKSPACE),
    });
    let key = computer.key.clone();
    Told { key, session }
}

fn is_starting(computer: &Computer) -> bool {
    let mut all = [LIST, APPROVE_PROJECT, APPROVE_WORKSPACE].into_iter();
    let is_open = |operation| computer.offers.of(ENTORHINAL, operation) == Offer::NotKnownYet;
    computer.session.is_some() && all.any(is_open)
}

impl Folders {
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
    ) -> Option<Order<ComputerKey, FoldersPage>> {
        Some(match its {
            Does::Ask { id, computer } => {
                let session = facts.computer_with_key(&computer)?.session?;
                self.out.insert(id, now.steady);
                Order::Ask {
                    number: self.numbers.give(Ordered::List(id)),
                    session,
                    call: Call {
                        service: ENTORHINAL,
                        operation: LIST,
                        params: "{}".to_owned(),
                    },
                    patience: self.patience.millis(),
                }
            }
            Does::Approve(call) => Order::Tap(Tap {
                computer: facts.computer_with_key(&call.computer)?.id,
                number: self.numbers.give(Ordered::Approval(call.id)),
                change: Change::Call {
                    call: Call {
                        service: ENTORHINAL,
                        operation: call.operation(),
                        params: call.params,
                    },
                    // A computer has one check open at a time, and would refuse a second one.
                    lane: Lane::InTurn("folders".to_owned()),
                    check: Some(LONGEST_CHECK),
                },
                until: None,
            }),
        })
    }

    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Facts, now: Now) -> Orders {
        let mut orders = Vec::new();
        let computers: Vec<Told> = facts.computers.iter().map(told_of).collect();
        if computers != self.told {
            self.told.clone_from(&computers);
            orders.extend(self.tells(Its::Computers(computers), facts, now));
        }
        let comes_to_front = facts.in_front && !self.was_in_front;
        self.was_in_front = facts.in_front;
        if comes_to_front && self.page.is_some() {
            orders.extend(self.tells(Its::Look, facts, now));
        }
        orders
    }

    /// The page goes behind everything else, whole, and only when it's another one.
    fn with_the_page(&mut self, mut orders: Orders, facts: &Facts) -> Orders {
        let Some((number, computer)) = &self.page else {
            return orders;
        };
        let its = facts.computer_with_key(computer);
        let around = its.map(|its| (its.name.clone(), is_starting(its)));
        if !self.is_news && around == self.around {
            return orders;
        }
        self.is_news = false;
        self.around.clone_from(&around);
        let page = self.rules.page().zip(around);
        let page = page.map(|(page, (on, is_starting))| FoldersPage {
            on,
            is_starting,
            its: Arc::new(page),
        });
        match page {
            Some(page) if self.shown.as_ref() == Some(&page) => {}
            Some(page) => {
                orders.push(Order::Shows(*number, page.clone()));
                self.shown = Some(page);
            }
            // The computer isn't paired any more, and there is nothing left to say about its folders.
            None => {
                orders.push(Order::Ends(*number, None));
                self.page = None;
            }
        }
        orders
    }
}

impl Feature for Folders {
    const NAME: &'static str = "folders";
    const CHANGES: &'static [(&'static str, &'static str)] = &[
        (ENTORHINAL, APPROVE_PROJECT),
        (ENTORHINAL, APPROVE_WORKSPACE),
    ];
    // An old "Approved" might not be true any more, so no list is kept.
    const KEEPS: usize = 0;
    type Open = ComputerKey;
    type Input = OnFolders;
    type Page = FoldersPage;

    // It needs no chance: the same approval twice does no harm, and the list says how a folder stands.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(
        &mut self,
        event: Event<ComputerKey, OnFolders>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut orders = self.looks_around(facts, now);
        match event {
            Event::Opened(number, computer) => {
                self.page = Some((number, computer.clone()));
                self.shown = None;
                orders.extend(self.tells(Its::Open(computer), facts, now));
            }
            Event::Closed(_) => {
                self.page = None;
                orders.extend(self.tells(Its::Close, facts, now));
                // The rules wait for one end of each question, and nobody else ends one that is forgotten.
                for (id, _) in std::mem::take(&mut self.out) {
                    let number = self.numbers.take_its(&Ordered::List(id));
                    orders.extend(number.map(Order::Forget));
                    orders.extend(self.tells(Its::Heard(id, Came::NoAnswer), facts, now));
                }
            }
            Event::Input(_, did) => {
                let its = match did {
                    OnFolders::Look => Its::Look,
                    OnFolders::Press(row) => Its::Press(row),
                    OnFolders::Approve(sheet) => Its::Approve(sheet),
                    OnFolders::Dismiss => Its::Dismiss,
                };
                orders.extend(self.tells(its, facts, now));
            }
            Event::Answered(number, result) => {
                if let Some(Ordered::List(id)) = self.numbers.take(number) {
                    let asked = self.out.remove(&id).unwrap_or(now.steady);
                    let came = match &result {
                        Ok(body) => Came::Answer(body),
                        Err(Failure::Refused { code, .. }) => Came::Refused(code),
                        Err(
                            Failure::TooSlow
                            | Failure::Lost
                            | Failure::NotThere(_)
                            | Failure::NotSent,
                        ) => Came::NoAnswer,
                    };
                    match &result {
                        Ok(_) | Err(Failure::Refused { .. }) => {
                            self.patience.learn(asked, now.steady);
                        }
                        Err(Failure::TooSlow) => self.patience.was_too_short(),
                        Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {}
                    }
                    orders.extend(self.tells(Its::Heard(id, came), facts, now));
                }
            }
            Event::Tapped(number, end) => {
                if let Some(Ordered::Approval(id)) = self.numbers.take(number) {
                    let end = match &end {
                        TapEnd::Done(body) => End::Answer(body),
                        TapEnd::Refused { code, .. } => End::Refused(code),
                        TapEnd::NotSent | TapEnd::NotStored { .. } => End::NotSent,
                        TapEnd::MayHaveRun => End::NotKnown,
                    };
                    // One that doesn't know the member `expected_root` has refused it before it asked anybody. The rules send the same yes
                    // once more without it then, and that is a tap with a number of its own.
                    orders.extend(self.tells(Its::Ended(id, end), facts, now));
                }
            }
            // The rules have seen the facts already. Nothing typed is held here, and a yes leaves in the moment in which it's given.
            Event::Facts
            | Event::Locked
            | Event::Wakes
            | Event::WatchStands(_)
            | Event::Frame(..)
            | Event::WatchEnded(..)
            | Event::Signed(..)
            | Event::Found(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::DepositKey(..)
            | Event::Fetched(..) => {}
        }
        self.with_the_page(orders, facts)
    }

    fn wake_at(&self) -> Option<Millis> {
        None
    }
}
