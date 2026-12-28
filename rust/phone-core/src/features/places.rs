//! The questions and watches of all features, and the few places at each computer that they share.
//!
//! A service has a fixed number of places for all apps, and the chat and the lists need theirs. So the features have three questions
//! and four watches at a computer together, and the rest waits here. The uppermost page goes first, then the other open pages, and
//! then what a feature does by itself; among these, whoever has waited longest.
//!
//! A question ends within its patience, so everybody gets a turn. A watch can stay for hours. When the uppermost page needs a place
//! for one and has none, the newest watch of the least important feature is closed. That feature hears that it's lost.
//!
//! One feature can have a watch that always stands. It counts for nothing here: it goes at once, and never makes room.
//!
//! **Nothing goes before the computer has said whether it offers it.** The services of a computer start one after the other, and what
//! begins with a session would ask too early. The refusal reads like that of a computer that can't do it at all, and a feature may believe
//! it until the next session. So each question and each watch waits here for the word about its own operation, and takes no place meanwhile.
//! That word comes within seconds: by then the driver says that nothing more is added.
//!
//! **Whoever waits here has nobody else who looks after the computer.** So when nothing has come from one for ten seconds, although a
//! question is out there, the keeper of the connections hears of it, as it does from a chat. And it hears when something has come.

use std::collections::{BTreeMap, BTreeSet};

use phone_chat::{Life, Number as Wire};
use phone_feature::{ComputerId, Event, Facts, Failure, Millis, Number, Parcel, Session};
use phone_views::ComputerKey;

use crate::calls::Call;
use crate::chatting::{ChatOrder, ChatRefusal, ChatReport};
use crate::driver::SessionId;

const QUESTIONS: usize = 3;
const WATCHES: usize = 4;

/// After so long without a word, somebody has to look whether the computer is still there.
const WAITS: Millis = 10 * 1_000;
/// That a computer is there is said once in this time.
const SAYS_IT_ONCE_IN: Millis = 1_000;

/// How important a feature is just now. The first is the most important.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Rank {
    OnTop,
    Open,
    /// It has no page open.
    Unseen,
}

/// Something for one of the features, by its place in the box.
pub(super) type For = (usize, Event<Parcel, Parcel>);

/// Whose it is, in which session, and what it calls.
pub(super) struct Wanted {
    pub feature: usize,
    pub number: Number,
    pub session: Session,
    pub id: ComputerId,
    pub computer: ComputerKey,
    pub call: Call,
    /// It's the watch that always stands.
    pub always: bool,
    /// How long the answer may take. `None` for a watch.
    pub patience: Option<Millis>,
}

struct One {
    its: Wanted,
    /// Since when the driver has it.
    out: Option<Millis>,
}

/// See the head of this module.
#[derive(Default)]
pub(super) struct Places {
    last: u64,
    /// By the numbers that the driver knows. A later one is a higher one, and none is used twice.
    all: BTreeMap<u64, One>,
    /// When something has last come from each computer, or when it was last said that nothing has.
    heard: BTreeMap<ComputerId, Millis>,
    /// When it was last said that the computer is there.
    said: BTreeMap<ComputerId, Millis>,
    /// For the keeper.
    signs: Vec<Life>,
}

impl Places {
    pub fn wants(&mut self, its: Wanted) {
        self.last += 1;
        self.all.insert(self.last, One { its, out: None });
    }

    pub fn has(&self, feature: usize, number: Number) -> bool {
        self.find(feature, number).is_some()
    }

    fn find(&self, feature: usize, number: Number) -> Option<u64> {
        let mut all = self.all.iter();
        let (wire, _) =
            all.find(|(_, one)| one.its.feature == feature && one.its.number == number)?;
        Some(*wire)
    }

    /// Nobody waits for it any more. Gives what the driver has to hear.
    pub fn forgets(&mut self, feature: usize, number: Number) -> Option<ChatOrder> {
        let wire = self.find(feature, number)?;
        let one = self.all.remove(&wire)?;
        one.out.is_some().then(|| one.ends(wire))
    }

    /// It mustn't leave any more. Gives what the driver has to hear if it has it already, and else its end.
    pub fn takes_back(
        &mut self,
        feature: usize,
        number: Number,
    ) -> (Option<ChatOrder>, Option<For>) {
        let wire = self.find(feature, number);
        let its = wire.and_then(|wire| self.all.get(&wire).map(|one| (wire, one)));
        match its.filter(|(_, one)| one.its.patience.is_some()) {
            // It may wait there for its turn, and only the driver knows.
            Some((wire, one)) if one.out.is_some() => (Some(ChatOrder::TakeBack(Wire(wire))), None),
            Some((wire, _)) => {
                self.all.remove(&wire);
                let not_sent = Event::Answered(number, Err(Failure::NotSent));
                (None, Some((feature, not_sent)))
            }
            None => (None, None),
        }
    }

    /// The same as [`forgets`](Self::forgets) for everything.
    pub fn forgets_all(&mut self) -> Vec<ChatOrder> {
        let all = std::mem::take(&mut self.all).into_iter();
        let out = all.filter(|(_, one)| one.out.is_some());
        out.map(|(wire, one)| one.ends(wire)).collect()
    }

    /// Ends what was in a session that isn't among these any more. The driver has forgotten it by itself.
    pub fn sessions_are(&mut self, facts: &Facts) -> Vec<For> {
        let is_over = |one: &One| facts.computer_in(one.its.session).is_none();
        let over = self.all.extract_if(.., |_, one| is_over(one));
        over.map(|(_, one)| one.its.lost()).collect()
    }

    /// Lets go what may go now. `is_decided` says whether the computer has said by now if it offers what this one calls. Gives the orders for
    /// the driver, and what a watch hears that has to make room.
    pub fn go_on(
        &mut self,
        rank: impl Fn(usize) -> Rank,
        is_decided: impl Fn(&Wanted) -> bool,
        now: Millis,
    ) -> (Vec<ChatOrder>, Vec<For>) {
        let (mut orders, mut lost) = (Vec::new(), Vec::new());
        for (wire, one) in &mut self.all {
            if one.its.always && one.out.is_none() && is_decided(&one.its) {
                one.out = Some(now);
                orders.push(one.its.order(*wire));
            }
        }
        let waiting = self.all.values().filter(|one| one.out.is_none());
        let waiting: BTreeSet<_> = waiting
            .map(|one| (one.its.session, one.its.patience.is_none()))
            .collect();
        for (session, is_watch) in waiting {
            while let Some((wire, one)) = self.next(session, is_watch, &rank, &is_decided) {
                let is_first = rank(one.its.feature) == Rank::OnTop;
                let most = if is_watch { WATCHES } else { QUESTIONS };
                if self.out(session, is_watch).count() >= most {
                    let others = self.out(session, is_watch);
                    let least = others.max_by_key(|(wire, one)| (rank(one.its.feature), **wire));
                    let gives_way = least.filter(|_| is_watch && is_first);
                    let gives_way =
                        gives_way.filter(|(_, one)| rank(one.its.feature) > Rank::OnTop);
                    let Some(other) = gives_way.map(|(wire, _)| *wire) else {
                        break;
                    };
                    if let Some(one) = self.all.remove(&other) {
                        orders.push(one.ends(other));
                        lost.push(one.its.lost());
                    }
                }
                if let Some(one) = self.all.get_mut(&wire) {
                    one.out = Some(now);
                    orders.push(one.its.order(wire));
                }
            }
        }
        (orders, lost)
    }

    fn out(&self, session: Session, is_watch: bool) -> impl Iterator<Item = (&u64, &One)> {
        self.of(session, is_watch)
            .filter(|(_, one)| one.out.is_some())
    }

    /// Without the watch that always stands: it takes none of the places.
    fn of(&self, session: Session, is_watch: bool) -> impl Iterator<Item = (&u64, &One)> {
        let is_one = move |one: &One| {
            let is_it = one.its.patience.is_none() == is_watch && !one.its.always;
            one.its.session == session && is_it
        };
        self.all.iter().filter(move |(_, one)| is_one(one))
    }

    /// Whose turn is next.
    fn next(
        &self,
        session: Session,
        is_watch: bool,
        rank: impl Fn(usize) -> Rank,
        is_decided: impl Fn(&Wanted) -> bool,
    ) -> Option<(u64, &One)> {
        let waiting = self
            .of(session, is_watch)
            .filter(|(_, one)| one.out.is_none() && is_decided(&one.its));
        let next = waiting.min_by_key(|(wire, one)| (rank(one.its.feature), **wire));
        next.map(|(wire, one)| (*wire, one))
    }

    /// What a report of the driver says to a feature. `None` for one that crosses the order to give it up.
    pub fn hears(&mut self, report: ChatReport, now: Millis) -> Option<For> {
        let (Wire(wire), is_end) = match &report {
            ChatReport::Answered(wire, _)
            | ChatReport::TooSlow(wire)
            | ChatReport::DidNotRun(wire)
            | ChatReport::WatchEnded(wire, _) => (*wire, true),
            ChatReport::WatchStands(wire) | ChatReport::Notice(wire, _) => (*wire, false),
        };
        let its = &self.all.get(&wire)?.its;
        let (feature, number, id) = (its.feature, its.number, its.id);
        if is_a_word(&report) {
            self.has_come_from(id, now);
        }
        if is_end {
            self.all.remove(&wire);
        }
        let event = match report {
            ChatReport::Answered(_, result) => Event::Answered(number, result.map_err(meaning)),
            ChatReport::TooSlow(_) => Event::Answered(number, Err(Failure::TooSlow)),
            ChatReport::WatchStands(_) => Event::WatchStands(number),
            ChatReport::Notice(_, body) => Event::Frame(number, body),
            ChatReport::WatchEnded(_, result) => Event::WatchEnded(number, result.map_err(meaning)),
            ChatReport::DidNotRun(_) => Event::Answered(number, Err(Failure::NotSent)),
        };
        Some((feature, event))
    }
}

/// Whether it comes from the computer itself. The end of a patience or of a way doesn't.
fn is_a_word(report: &ChatReport) -> bool {
    match report {
        ChatReport::Answered(_, Err(why)) | ChatReport::WatchEnded(_, Err(why)) => {
            matches!(why, ChatRefusal::Service { .. })
        }
        ChatReport::TooSlow(_) | ChatReport::DidNotRun(_) => false,
        ChatReport::Answered(..)
        | ChatReport::WatchEnded(..)
        | ChatReport::WatchStands(_)
        | ChatReport::Notice(..) => true,
    }
}

impl Places {
    fn has_come_from(&mut self, computer: ComputerId, now: Millis) {
        self.heard.insert(computer, now);
        let last = self.said.get(&computer);
        if last.is_none_or(|last| now - last >= SAYS_IT_ONCE_IN) {
            self.said.insert(computer, now);
            self.signs.push(Life::Heard(computer));
        }
    }

    /// When somebody has to look after a computer, by a question that is out there.
    fn waits_until(&self, one: &One) -> Option<Millis> {
        let asked = one.out.filter(|_| one.its.patience.is_some())?;
        let heard = self.heard.get(&one.its.id).copied();
        Some(asked.max(heard.unwrap_or(asked)).saturating_add(WAITS))
    }

    pub fn wake_at(&self) -> Option<Millis> {
        let waits = self.all.values().filter_map(|one| self.waits_until(one));
        waits.min()
    }

    /// The time has come to look who has heard nothing for too long.
    pub fn tick(&mut self, now: Millis) {
        let is_late = |one: &&One| self.waits_until(one).is_some_and(|until| until <= now);
        let late = self.all.values().filter(is_late).map(|one| one.its.id);
        for computer in late.collect::<BTreeSet<_>>() {
            self.heard.insert(computer, now);
            // The next word ends that wait, however soon it comes.
            self.said.remove(&computer);
            self.signs.push(Life::Waits(computer));
        }
    }

    pub fn take_signs(&mut self) -> Vec<Life> {
        std::mem::take(&mut self.signs)
    }
}

impl One {
    /// What ends it at the driver.
    fn ends(&self, wire: u64) -> ChatOrder {
        match self.its.patience {
            Some(_) => ChatOrder::Forget(Wire(wire)),
            None => ChatOrder::Close(Wire(wire)),
        }
    }
}

impl Wanted {
    fn order(&self, wire: u64) -> ChatOrder {
        let (number, session) = (Wire(wire), SessionId(self.session));
        let (computer, call) = (self.computer.clone(), self.call.clone());
        match self.patience {
            Some(patience) => ChatOrder::Call {
                number,
                computer,
                session,
                call,
                patience,
            },
            None => ChatOrder::Watch {
                number,
                computer,
                session,
                call,
            },
        }
    }

    /// The word that it has come to nothing.
    pub fn lost(&self) -> For {
        let lost = Err(Failure::Lost);
        let event = match self.patience {
            Some(_) => Event::Answered(self.number, lost),
            None => Event::WatchEnded(self.number, lost.map(|_: Vec<u8>| ())),
        };
        (self.feature, event)
    }
}

fn meaning(refusal: ChatRefusal) -> Failure {
    match refusal {
        ChatRefusal::Service {
            code,
            message,
            detail,
        } => Failure::Refused {
            code,
            detail: detail.map(|detail| detail.to_string().into()),
            message: Some(message).filter(|message| !message.is_empty()),
        },
        ChatRefusal::WayLost(_) => Failure::Lost,
        ChatRefusal::NotThere { reasons, .. } => Failure::NotThere(reasons),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wanted(feature: usize, number: u64, session: Session, is_watch: bool) -> Wanted {
        Wanted {
            feature,
            number: Number(number),
            session,
            id: ComputerId(u32::try_from(session).expect("a small one")),
            computer: "studio".into(),
            call: Call {
                service: "prefrontal",
                operation: "rooms.list_for_user",
                params: "{}".to_owned(),
            },
            always: false,
            patience: (!is_watch).then_some(5),
        }
    }

    /// What goes out, as the numbers of the driver.
    fn goes(orders: &[ChatOrder]) -> Vec<u64> {
        let number = |order: &ChatOrder| match order {
            ChatOrder::Call { number, .. } | ChatOrder::Watch { number, .. } => Some(number.0),
            ChatOrder::Forget(_) | ChatOrder::TakeBack(_) | ChatOrder::Close(_) => None,
        };
        orders.iter().filter_map(number).collect()
    }

    /// The first feature is uppermost, the second one open, and the third one has no page.
    fn rank(feature: usize) -> Rank {
        [Rank::OnTop, Rank::Open, Rank::Unseen][feature]
    }

    fn is_decided(_: &Wanted) -> bool {
        true
    }

    /// The service of three questions is still starting. They hold up neither the others of their kind nor each other.
    #[test]
    fn what_may_still_be_offered_waits_without_a_place() {
        let mut places = Places::default();
        for number in 0..4 {
            places.wants(wanted(0, number, 7, false));
        }
        for number in 4..8 {
            places.wants(wanted(2, number, 7, false));
        }
        let later = |its: &Wanted| its.feature == 2;
        assert_eq!(goes(&places.go_on(rank, later, 0).0), [5, 6, 7]);
        assert!(places.go_on(rank, later, 0).0.is_empty());
        for wire in [5, 6] {
            places.hears(ChatReport::Answered(Wire(wire), Ok(Vec::new())), 0);
        }
        assert_eq!(goes(&places.go_on(rank, is_decided, 0).0), [1, 2]);
    }

    #[test]
    fn three_questions_go_and_the_uppermost_page_is_next() {
        let mut places = Places::default();
        for feature in [2, 1, 2, 1, 2, 0] {
            places.wants(wanted(feature, places.last, 7, false));
        }
        // Another computer has places of its own.
        places.wants(wanted(2, 90, 8, false));
        let (orders, lost) = places.go_on(rank, is_decided, 0);
        assert_eq!(goes(&orders), [6, 2, 4, 7]);
        assert_eq!(lost, []);
        assert!(places.go_on(rank, is_decided, 0).0.is_empty());
        // A place is free after an end and after something was given up, and nobody hears twice of the same number.
        let end = ChatReport::Answered(Wire(6), Ok(Vec::new()));
        assert!(places.hears(end.clone(), 0).is_some());
        assert_eq!(places.hears(end, 0), None);
        assert_eq!(goes(&places.go_on(rank, is_decided, 0).0), [1]);
        let order = places.forgets(1, Number(1));
        assert_eq!(order, Some(ChatOrder::Forget(Wire(2))));
        assert_eq!(goes(&places.go_on(rank, is_decided, 0).0), [3]);
        // One that hasn't left is nothing to the driver.
        assert_eq!(places.forgets(2, Number(4)), None);
        assert!(!places.has(2, Number(4)));
    }

    #[test]
    fn a_watch_makes_room_only_for_the_uppermost_page() {
        let mut places = Places::default();
        for feature in [2, 2, 1, 1] {
            places.wants(wanted(feature, places.last, 7, true));
        }
        assert_eq!(goes(&places.go_on(rank, is_decided, 0).0), [3, 4, 1, 2]);
        places.wants(wanted(1, 50, 7, true));
        assert!(places.go_on(rank, is_decided, 0).0.is_empty());
        places.wants(wanted(0, 60, 7, true));
        let (orders, lost) = places.go_on(rank, is_decided, 0);
        assert_eq!(orders[0], ChatOrder::Close(Wire(2)));
        assert_eq!(goes(&orders), [6]);
        let ended = Event::WatchEnded(Number(1), Err(Failure::Lost));
        assert_eq!(lost, [(2, ended)]);
        // Of its own watches none goes for another one.
        for number in 61..64 {
            places.wants(wanted(0, number, 7, true));
        }
        assert_eq!(goes(&places.go_on(rank, is_decided, 0).0), [7, 8, 9]);
        places.wants(wanted(0, 70, 7, true));
        assert!(places.go_on(rank, is_decided, 0).0.is_empty());
    }

    /// One that waits here has surely not left, and of one that is out only the driver can say it.
    #[test]
    fn a_question_that_is_taken_back_leaves_only_if_it_has_left_already() {
        let mut places = Places::default();
        for number in 0..4 {
            places.wants(wanted(0, number, 7, false));
        }
        assert_eq!(goes(&places.go_on(rank, is_decided, 0).0), [1, 2, 3]);
        let not_sent = |number| (0, Event::Answered(Number(number), Err(Failure::NotSent)));
        assert_eq!(places.takes_back(0, Number(3)), (None, Some(not_sent(3))));
        let order = ChatOrder::TakeBack(Wire(1));
        assert_eq!(places.takes_back(0, Number(0)), (Some(order), None));
        assert_eq!(places.takes_back(0, Number(9)), (None, None));
        let end = places.hears(ChatReport::DidNotRun(Wire(1)), 0);
        assert_eq!(end, Some(not_sent(0)));
        assert!(!places.has(0, Number(0)));
        assert!(places.has(0, Number(1)));
    }

    /// A computer that asks the person must be heard, also while four watches stand and the uppermost page wants a fifth one.
    #[test]
    fn the_watch_that_always_stands_takes_no_place_and_gives_none() {
        let mut places = Places::default();
        for number in 0..5 {
            places.wants(wanted(1, number, 7, true));
        }
        let always = Wanted {
            always: true,
            ..wanted(2, 50, 7, true)
        };
        places.wants(always);
        assert_eq!(goes(&places.go_on(rank, is_decided, 0).0), [6, 1, 2, 3, 4]);
        for number in 60..64 {
            places.wants(wanted(0, number, 7, true));
        }
        let (orders, lost) = places.go_on(rank, is_decided, 0);
        assert_eq!(goes(&orders), [7, 8, 9, 10]);
        assert_eq!(lost.len(), 4);
        assert!(places.has(2, Number(50)));
    }

    #[test]
    fn the_keeper_hears_of_a_computer_that_says_nothing_for_ten_seconds() {
        let mut places = Places::default();
        let studio = ComputerId(7);
        // One that still waits here asks nobody, and a watch may be silent for hours.
        for number in 0..4 {
            places.wants(wanted(1, number, 7, false));
        }
        places.wants(wanted(1, 9, 8, true));
        places.go_on(rank, is_decided, 1_000);
        assert_eq!(places.wake_at(), Some(11_000));
        let answered = |wire| ChatReport::Answered(Wire(wire), Ok(Vec::new()));
        places.hears(answered(1), 5_000);
        places.hears(answered(2), 5_500);
        // The end of a patience says nothing about whether it's there.
        places.hears(ChatReport::TooSlow(Wire(3)), 6_000);
        assert_eq!(places.take_signs(), [Life::Heard(studio)]);
        assert_eq!(places.wake_at(), None);
        places.go_on(rank, is_decided, 7_000);
        assert_eq!(places.wake_at(), Some(17_000));
        places.tick(17_000);
        assert_eq!(places.take_signs(), [Life::Waits(studio)]);
        assert_eq!(places.wake_at(), Some(27_000));
        places.hears(answered(4), 17_100);
        assert_eq!(places.take_signs(), [Life::Heard(studio)]);
        assert_eq!(places.wake_at(), None);
    }
}
