//! Joins [`phone_members`] to the core: making a room, and who is in one.
//!
//! The rules live as long as the app, because a tap can outlive its page. The open room is in the facts, read from the same answers as
//! its page, so nothing is asked here.

use std::sync::Arc;

use phone_feature::causes::{self, Reasons, Trouble, Wanted};
use phone_feature::{
    BoardTrouble, Call, Change, ChatOf, Computer, ComputerKey, ComputerName, Event, Facts, Feature,
    Fonso as Known, FonsoId, Lane, Millis, Now, Numbers, Offer, Order, Owed, PageNumber, Portrait,
    Random, Reach, Tap, TapEnd,
};
use phone_members::{
    Around, Computer as Told, Did, End, Event as Its, Fonso, Members as Rules, Offers, Open,
    Order as Does, Page, RoomPage, TapId,
};
use phone_wire::services::PREFRONTAL;

use crate::faces::{FaceOf, faces_of};

const REPAIR: &str = "rooms.repair";

type Orders = Vec<Order<Open, MembersPage>>;

/// The page: the sheet "New room", or everything about changing the open room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MembersPage {
    /// Everything that the rules say. **[`Page::Made`] is the last word of its page,** which is over with it.
    pub its: Arc<Page>,
    /// The paired computers, for their names.
    pub computers: Arc<[MembersComputer]>,
    /// The pictures of all Fonsos that the open sheet shows, in the size of a row.
    pub faces: Arc<[FaceOf]>,
    /// Why nothing newer comes of the open room although its computer answers. It's the word of the room's own page, so that the members say the
    /// same as that one. While the members aren't known, it stands in their place, and so does a computer whose [`reach`](MembersComputer::reach) says
    /// that it doesn't answer. It goes by itself as soon as the room was read again.
    pub trouble: Option<BoardTrouble>,
    /// More about a new room that wasn't made or a change of the open room that wasn't done, where the page says only that and the computer
    /// has said why.
    pub refused: Option<Box<Trouble>>,
    /// The same for a repair of the open room.
    pub repair_refused: Option<Box<Trouble>>,
}

/// A computer that can make a room or has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MembersComputer {
    /// Which one.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<ComputerName>,
    /// Whether it answers.
    pub reach: Reach,
}

/// The rules, and what they needn't know: numbers, names, pictures, and which page is open.
#[derive(Debug, Default)]
pub struct Members {
    rules: Rules,
    numbers: Numbers<TapId>,
    page: Option<PageNumber>,
    /// What the rules were told last.
    told: Option<Around>,
    /// The Fonsos in the facts that [`told`](Self::told) was made of.
    fonsos: Arc<[Known]>,
    portraits: Vec<Portrait>,
    shown: Option<MembersPage>,
}

fn told_of(computer: &Computer) -> Told {
    let offers = |operation| match computer.offers.of(PREFRONTAL, operation) {
        Offer::Yes => Some(true),
        Offer::No => Some(false),
        Offer::NotKnownYet => None,
    };
    Told {
        key: computer.key.clone(),
        answers: computer.reach == Reach::Answering,
        offers: Offers {
            create: offers("rooms.create"),
            invite: offers("rooms.invite"),
            remove: offers("rooms.remove"),
            leave: offers("rooms.leave"),
            end: offers("rooms.adjourn"),
            repair: offers(REPAIR),
        },
    }
}

fn fonso_of(its: &Known, facts: &Facts) -> Fonso {
    let on = its.on.and_then(|on| facts.computer(on));
    Fonso {
        id: its.id.clone(),
        name: its.name.clone(),
        on: on.map(|on| on.key.clone()),
        session: match &its.chat {
            ChatOf::At {
                harness, session, ..
            } => Some((harness.clone(), session.clone())),
            _ => None,
        },
    }
}

impl Members {
    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Facts, now: Now) -> Orders {
        let computers: Vec<Told> = facts.computers.iter().map(told_of).collect();
        let is_same = self.told.as_ref().is_some_and(|told| {
            told.computers == computers
                && told.room == facts.open_room
                && Arc::ptr_eq(&self.fonsos, &facts.fonsos)
        });
        if is_same {
            return Vec::new();
        }
        self.fonsos = facts.fonsos.clone();
        let around = Around {
            computers,
            fonsos: (facts.fonsos.iter().map(|its| fonso_of(its, facts))).collect(),
            room: facts.open_room.clone(),
        };
        self.told = Some(around.clone());
        self.tells(Its::Around(around), facts, now)
    }

    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its<'_>, facts: &Facts, now: Now) -> Orders {
        let does = self.rules.handle(event, now.steady).into_iter();
        does.filter_map(|its| self.order(its, facts)).collect()
    }

    /// The rules know these facts, so a computer that they name is there.
    fn order(&mut self, its: Does, facts: &Facts) -> Option<Order<Open, MembersPage>> {
        let id_of = |key: &ComputerKey| facts.computer_with_key(key).map(|its| its.id);
        Some(match its {
            Does::Tap { id, computer, tap } => Order::Tap(Tap {
                computer: id_of(&computer)?,
                number: self.numbers.give(id),
                change: Change::Known(tap),
                until: None,
            }),
            Does::Repair {
                id,
                computer,
                room,
                params,
            } => Order::Tap(Tap {
                computer: id_of(&computer)?,
                number: self.numbers.give(id),
                change: Change::Call {
                    expects: &[],
                    call: Call {
                        service: PREFRONTAL,
                        operation: REPAIR,
                        params,
                    },
                    lane: Lane::InTurn(room.as_str().to_owned()),
                    check: None,
                },
                until: None,
            }),
            Does::Dismiss {
                computer,
                room,
                send_id,
            } => {
                let owed = Owed::PostSettled {
                    room: room.as_str().to_owned(),
                    post: (*send_id).to_owned(),
                };
                Order::Owes(id_of(&computer)?, owed)
            }
            Does::Read { room, mark } => Order::ReadsRoom(room, mark),
        })
    }

    /// The page goes behind everything else, whole, and only when it's another one.
    fn with_the_page(&mut self, mut orders: Orders, facts: &Facts) -> Orders {
        let Some(number) = self.page else {
            return orders;
        };
        let Some(its) = self.rules.page() else {
            return orders;
        };
        let is_over = matches!(its, Page::Made(_));
        let (portraits, faces) = faces_of(shows(&its), facts);
        // The pictures of a page end with it.
        if !is_over && portraits != self.portraits {
            self.portraits.clone_from(&portraits);
            orders.push(Order::Portraits(number, portraits));
        }
        let computers = facts.computers.iter().map(|its| MembersComputer {
            key: its.key.clone(),
            name: its.name.clone(),
            reach: its.reach,
        });
        let trouble = (facts.room_trouble).filter(|_| matches!(its, Page::Room(_)));
        let say = |refusal: Option<(ComputerKey, &Reasons)>| {
            let (computer, reasons) = refusal?;
            causes::say(facts, &computer, PREFRONTAL, Wanted::Change, reasons).map(Box::new)
        };
        let unknown = self.rules.unknown_refusals();
        let page = MembersPage {
            refused: say(unknown.change),
            repair_refused: say(unknown.repair),
            its: Arc::new(its),
            computers: computers.collect(),
            faces: faces.into(),
            trouble,
        };
        if is_over {
            self.page = None;
            orders.push(Order::Ends(number, Some(page)));
        } else if self.shown.as_ref() != Some(&page) {
            self.shown = Some(page.clone());
            orders.push(Order::Shows(number, page));
        }
        orders
    }
}

/// The Fonsos whose pictures the open sheet needs.
fn shows(page: &Page) -> Vec<FonsoId> {
    match page {
        Page::NewRoom(page) => {
            let chosen = page.draft.fonsos.iter();
            let chosen = chosen.filter_map(|its| its.fonso.clone());
            chosen
                .chain(page.fonsos.iter().map(|its| its.fonso.clone()))
                .collect()
        }
        Page::Made(_) => Vec::new(),
        Page::Room(page) => shows_in_a_room(page),
    }
}

fn shows_in_a_room(page: &RoomPage) -> Vec<FonsoId> {
    match page.look {
        phone_members::Look::Nothing => Vec::new(),
        phone_members::Look::Members => {
            let inviting = page
                .inviting
                .iter()
                .filter_map(|its| its.whom.fonso.clone());
            let refused = page.refused.iter().filter_map(|its| its.whom.as_ref());
            let refused = refused.filter_map(|its| its.fonso.clone());
            let members = page.members.iter().flatten();
            let members = members.filter_map(|its| its.fonso.clone());
            inviting.chain(refused).chain(members).collect()
        }
        phone_members::Look::Invite => page
            .candidates
            .iter()
            .map(|its| its.fonso.clone())
            .collect(),
    }
}

impl Feature for Members {
    const NAME: &'static str = "members";
    const CHANGES: &'static [(&'static str, &'static str)] = &[(PREFRONTAL, REPAIR)];
    // The screens keep what stands in the sheet, and a room says everything else itself.
    const KEEPS: usize = 0;
    type Open = Open;
    type Input = Did;
    type Page = MembersPage;

    // The core gives each tap its id, and a repair has none.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(&mut self, event: Event<Open, Did>, facts: &Arc<Facts>, now: Now) -> Orders {
        let mut orders = self.looks_around(facts, now);
        match event {
            Event::Opened(number, open) => {
                self.page = Some(number);
                (self.shown, self.portraits) = (None, Vec::new());
                orders.extend(self.tells(Its::Open(open), facts, now));
            }
            Event::Closed(_) => {
                self.page = None;
                orders.extend(self.tells(Its::Close, facts, now));
            }
            Event::Input(_, did) => orders.extend(self.tells(Its::Did(did), facts, now)),
            Event::Tapped(number, end) => {
                if let Some(id) = self.numbers.take(number) {
                    let end = match &end {
                        TapEnd::Done(body) => End::Answer(body),
                        TapEnd::Refused { code, detail, .. } => End::Refused {
                            code,
                            detail: detail.as_deref(),
                        },
                        TapEnd::NotSent => End::NotSent,
                        TapEnd::NotStored { is_full } => End::NotStored { is_full: *is_full },
                        TapEnd::MayHaveRun => End::NotKnown,
                    };
                    orders.extend(self.tells(Its::Ended(id, end), facts, now));
                }
            }
            Event::Wakes => orders.extend(self.tells(Its::Tick, facts, now)),
            // The rules have seen the facts already. Nothing here is secret, and nothing is asked, watched or kept.
            Event::Facts
            | Event::Locked
            | Event::Answered(..)
            | Event::WatchStands(_)
            | Event::Frame(..)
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
            | Event::Fetched(..) => {}
        }
        self.with_the_page(orders, facts)
    }

    fn wake_at(&self) -> Option<Millis> {
        self.rules.wake_at()
    }
}
