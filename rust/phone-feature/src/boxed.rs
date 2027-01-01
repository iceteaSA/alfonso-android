//! How the core holds features without knowing them.

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use crate::PageNumber;
use crate::events::{Event, Order};
use crate::facts::Facts;
use crate::feature::{Feature, MessageWords};
use crate::told::ToldKind;
use crate::waits::Waits;
use phone_views::{ComputerKey, Millis, Now};

/// Something of a feature that the core carries and never opens: what a page is opened with, an input, or a page. Only whoever
/// knows the feature knows its type.
#[derive(Clone)]
pub struct Parcel(Arc<dyn Any + Send + Sync>);

impl Parcel {
    /// Wraps it.
    pub fn new<T: Send + Sync + 'static>(what: T) -> Self {
        Self(Arc::new(what))
    }

    /// What is in it. `None` if it's of another type.
    pub fn open<T: Clone + Send + Sync + 'static>(self) -> Option<T> {
        let what = self.0.downcast::<T>().ok()?;
        Some(Arc::unwrap_or_clone(what))
    }
}

/// The same one, and not one that says the same: the core can't compare them.
impl PartialEq for Parcel {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// Nothing of what is in it, because that can be what the person has typed.
impl fmt::Debug for Parcel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Parcel(..)")
    }
}

/// A feature in the core's box, with its types hidden.
pub struct Boxed {
    /// See [`Feature::NAME`].
    pub name: &'static str,
    /// See [`Feature::CHANGES`].
    pub changes: &'static [(&'static str, &'static str)],
    /// See [`Feature::KEEPS`].
    pub keeps: usize,
    /// See [`Feature::LASTS`].
    pub lasts: usize,
    /// See [`Feature::ALWAYS`].
    pub always: Option<(&'static str, &'static str)>,
    /// See [`Feature::TELLS`].
    pub tells: &'static [ToldKind],
    /// See [`Feature::FETCHES`].
    pub fetches: bool,
    /// See [`Feature::SEALS`].
    pub seals: bool,
    /// See [`Feature::LIES_OVER_THE_CHAT`].
    pub lies_over_the_chat: bool,
    of_a_card: fn(&str, &ComputerKey, &str) -> Option<Parcel>,
    feature: Box<dyn Hidden>,
}

/// A feature with the last rows that it has given for the bell. They're wrapped only when it gives others.
struct Held<F: Feature> {
    its: F,
    waits: Arc<[Waits<F::Open>]>,
    wrapped: Arc<[Waits<Parcel>]>,
}

/// A [`Feature`] without its types.
trait Hidden: Send {
    fn hears(
        &mut self,
        event: Event<Parcel, Parcel>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Vec<Order<Parcel, Parcel>>;
    fn begin_dispatch(&mut self, number: crate::Number, now: Now) -> crate::Dispatch;
    fn wake_at(&self) -> Option<Millis>;
    fn waits(&mut self) -> &Arc<[Waits<Parcel>]>;
    fn listed_artifact_is_page(&self, computer: &ComputerKey, id: &str) -> Option<bool>;
    fn words_of_message(&self, page: PageNumber, message: &str) -> Option<MessageWords<'_>>;
    fn outbox_model_names(&self) -> Option<&Arc<crate::causes::outbox::ModelNames>>;
}

impl Boxed {
    /// Puts a feature into a box.
    pub fn new<F: Feature>(feature: F) -> Self {
        Self {
            name: F::NAME,
            changes: F::CHANGES,
            keeps: F::KEEPS,
            lasts: F::LASTS,
            always: F::ALWAYS,
            tells: F::TELLS,
            fetches: F::FETCHES,
            seals: F::SEALS,
            lies_over_the_chat: F::LIES_OVER_THE_CHAT,
            of_a_card: |kind, computer, card| F::of_a_card(kind, computer, card).map(Parcel::new),
            feature: Box::new(Held {
                its: feature,
                waits: Arc::default(),
                wrapped: Arc::default(),
            }),
        }
    }

    /// See [`Feature::hears`]. What isn't of its types leads to a line in the record and to nothing else.
    pub fn hears(
        &mut self,
        event: Event<Parcel, Parcel>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Vec<Order<Parcel, Parcel>> {
        self.feature.hears(event, facts, now)
    }

    /// See [`Feature::begin_dispatch`].
    pub fn begin_dispatch(&mut self, number: crate::Number, now: Now) -> crate::Dispatch {
        self.feature.begin_dispatch(number, now)
    }

    /// See [`Feature::wake_at`].
    pub fn wake_at(&self) -> Option<Millis> {
        self.feature.wake_at()
    }

    /// See [`Feature::waits`]. It's the same piece as the last time when the feature has given the same.
    pub fn waits(&mut self) -> &Arc<[Waits<Parcel>]> {
        self.feature.waits()
    }

    /// See [`Feature::of_a_card`].
    pub fn of_a_card(&self, kind: &str, computer: &ComputerKey, card: &str) -> Option<Parcel> {
        (self.of_a_card)(kind, computer, card)
    }

    /// See [`Feature::listed_artifact_is_page`].
    pub fn listed_artifact_is_page(&self, computer: &ComputerKey, id: &str) -> Option<bool> {
        self.feature.listed_artifact_is_page(computer, id)
    }

    /// See [`Feature::words_of_message`].
    pub fn words_of_message(&self, page: PageNumber, message: &str) -> Option<MessageWords<'_>> {
        self.feature.words_of_message(page, message)
    }

    /// The model labels this feature already knows, if it owns the model picker.
    pub fn outbox_model_names(&self) -> Option<&Arc<crate::causes::outbox::ModelNames>> {
        self.feature.outbox_model_names()
    }
}

impl<F: Feature> Hidden for Held<F> {
    fn hears(
        &mut self,
        event: Event<Parcel, Parcel>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Vec<Order<Parcel, Parcel>> {
        let Some(event) = opened(event) else {
            debug_assert!(false, "a parcel for {} is of another type", F::NAME);
            // Or nobody would ever know why a page stays empty.
            return vec![Order::Note("a parcel was of another type".to_owned())];
        };
        let orders = self.its.hears(event, facts, now);
        orders.into_iter().map(wrapped).collect()
    }

    fn begin_dispatch(&mut self, number: crate::Number, now: Now) -> crate::Dispatch {
        self.its.begin_dispatch(number, now)
    }

    fn wake_at(&self) -> Option<Millis> {
        self.its.wake_at()
    }

    fn listed_artifact_is_page(&self, computer: &ComputerKey, id: &str) -> Option<bool> {
        self.its.listed_artifact_is_page(computer, id)
    }

    fn words_of_message(&self, page: PageNumber, message: &str) -> Option<MessageWords<'_>> {
        self.its.words_of_message(page, message)
    }

    fn outbox_model_names(&self) -> Option<&Arc<crate::causes::outbox::ModelNames>> {
        self.its.outbox_model_names()
    }

    fn waits(&mut self) -> &Arc<[Waits<Parcel>]> {
        let waits = self.its.waits();
        let is_empty = waits.is_empty() && self.waits.is_empty();
        if !is_empty && !Arc::ptr_eq(&waits, &self.waits) {
            let wrapped = waits.iter().map(|its| Waits {
                code: its.code,
                computer: its.computer.clone(),
                since: its.since,
                opens: Parcel::new(its.opens.clone()),
            });
            self.wrapped = wrapped.collect();
            self.waits = waits;
        }
        &self.wrapped
    }
}

fn opened<O, I>(event: Event<Parcel, Parcel>) -> Option<Event<O, I>>
where
    O: Clone + Send + Sync + 'static,
    I: Clone + Send + Sync + 'static,
{
    Some(match event {
        Event::Facts => Event::Facts,
        Event::Opened(page, what) => Event::Opened(page, what.open()?),
        Event::Input(page, what) => Event::Input(page, what.open()?),
        Event::Said(page, name, said) => Event::Said(page, name, said),
        Event::Closed(page) => Event::Closed(page),
        Event::Answered(number, result) => Event::Answered(number, result),
        Event::WatchStands(number) => Event::WatchStands(number),
        Event::Frame(number, body) => Event::Frame(number, body),
        Event::WatchEnded(number, result) => Event::WatchEnded(number, result),
        Event::Fetched(number, result) => Event::Fetched(number, result),
        Event::Tapped(number, end) => Event::Tapped(number, end),
        Event::Signed(number, end) => Event::Signed(number, end),
        Event::Checked(number, end) => Event::Checked(number, end),
        Event::Registered(number, end) => Event::Registered(number, end),
        Event::DepositKey(number, key) => Event::DepositKey(number, key),
        Event::Expects(computer, session, call, questions) => {
            Event::Expects(computer, session, call, questions)
        }
        Event::ExpectsNoMore(computer, session, call, answered) => {
            Event::ExpectsNoMore(computer, session, call, answered)
        }
        Event::Found(key, value) => Event::Found(key, value),
        Event::Android(number, end) => Event::Android(number, end),
        Event::Locked => Event::Locked,
        Event::Wakes => Event::Wakes,
    })
}

fn wrapped<O, P>(order: Order<O, P>) -> Order<Parcel, Parcel>
where
    O: Send + Sync + 'static,
    P: Send + Sync + 'static,
{
    match order {
        Order::Ask {
            number,
            session,
            call,
            patience,
        } => Order::Ask {
            number,
            session,
            call,
            patience,
        },
        Order::Watch {
            number,
            session,
            call,
        } => Order::Watch {
            number,
            session,
            call,
        },
        Order::Fetch {
            number,
            path,
            patience,
        } => Order::Fetch {
            number,
            path,
            patience,
        },
        Order::Forget(number) => Order::Forget(number),
        Order::TakeBack(number) => Order::TakeBack(number),
        Order::Tap(tap) => Order::Tap(tap),
        Order::TapOnce(tap) => Order::TapOnce(tap),
        Order::Sign {
            number,
            bytes,
            sentence,
        } => Order::Sign {
            number,
            bytes,
            sentence,
        },
        Order::SignByTap {
            number,
            computer,
            session,
            grant,
        } => Order::SignByTap {
            number,
            computer,
            session,
            grant,
        },
        Order::Check { number, what } => Order::Check { number, what },
        Order::Register { number, computer } => Order::Register { number, computer },
        Order::DepositKey(number) => Order::DepositKey(number),
        Order::Android { number, what } => Order::Android { number, what },
        Order::Keep { key, about, value } => Order::Keep { key, about, value },
        Order::Find(key) => Order::Find(key),
        Order::Shows(page, what) => Order::Shows(page, Parcel::new(what)),
        Order::Portraits(page, portraits) => Order::Portraits(page, portraits),
        Order::Dictates(page, fields) => Order::Dictates(page, fields),
        Order::Ends(page, what) => Order::Ends(page, what.map(Parcel::new)),
        Order::Calls(what) => Order::Calls(Parcel::new(what)),
        Order::GoTo(place) => Order::GoTo(place),
        Order::ResetIsRead(reset) => Order::ResetIsRead(reset),
        Order::Hire(hire) => Order::Hire(hire),
        Order::HireAgain(key) => Order::HireAgain(key),
        Order::HireSeen(key) => Order::HireSeen(key),
        Order::Owes(computer, what) => Order::Owes(computer, what),
        Order::SawNotices(seen) => Order::SawNotices(seen),
        Order::Tells(told) => Order::Tells(told),
        Order::ApprovalKeyFront(page, front) => Order::ApprovalKeyFront(page, front),
        Order::AskApprovalKeyAgain(page, computer) => Order::AskApprovalKeyAgain(page, computer),
        Order::ReadVaultHold(page, computer) => Order::ReadVaultHold(page, computer),
        Order::ServiceRules(page, computer) => Order::ServiceRules(page, computer),
        Order::PermissionsMayDiffer(computer) => Order::PermissionsMayDiffer(computer),
        Order::ReadsRoom(room, mark) => Order::ReadsRoom(room, mark),
        Order::ReadsWork(fonso, work) => Order::ReadsWork(fonso, work),
        Order::ReviewSeen(seen) => Order::ReviewSeen(seen),
        Order::Note(line) => Order::Note(line),
    }
}
