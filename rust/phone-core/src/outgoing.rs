//! What waits for the app, and what it gets next.

use std::collections::{BTreeSet, VecDeque};

use phone_alerts::{Gone, Show};
use phone_devices::Place;
use phone_feature::{GoTo, Parcel};
use phone_views::FonsoId;

use crate::calling::CallOrder;
use crate::kotlin::{Batch, Given, Question, QuestionNumber, Reply, View};
use crate::voicing::RecorderOrder;

/// After so many of one kind in a row, the next kind that waits gets its turn.
const IN_A_ROW: u32 = 4;

/// The kinds of what waits, the most important first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
enum Rank {
    /// Questions to Android, because some of them have only two seconds, and then the page with what waits for the
    /// person.
    NeedsPerson = 0,
    Reply = 1,
    /// The page that is shown. The facts that decide which screen there is belong to every page.
    InFront = 2,
    Other = 3,
}

const RANKS: [Rank; 4] = [Rank::NeedsPerson, Rank::Reply, Rank::InFront, Rank::Other];

/// Everything that is ready for the app. At most one batch waits for each page: the work loop makes the next one when the
/// last was fetched, and until then the changes gather in the page itself.
pub(crate) struct Outgoing {
    /// The questions to Android, those that are taken back, the orders to the recorder and about calls, what has to be deleted, the alerts
    /// that are over, and where to go.
    questions: VecDeque<Given>,
    replies: VecDeque<Reply>,
    /// In the order in which they began to wait.
    batches: Vec<Batch>,
    /// The work loop has more for these pages, and waits until their batch was fetched.
    more: BTreeSet<View>,
    /// The app has lost these pages, so it can use nothing but a whole one.
    lost: BTreeSet<View>,
    shown: View,
    beside_chat: Option<View>,
    /// The page of a feature that lies over it.
    on_top: Option<View>,
    last: Option<Rank>,
    in_a_row: u32,
    /// The kind that last got its turn although a more important one waited. The next turn goes to the kind after it, so
    /// that none of three less important ones waits for ever.
    turn: usize,
}

impl Outgoing {
    pub fn new(shown: View) -> Self {
        Self {
            questions: VecDeque::new(),
            replies: VecDeque::new(),
            batches: Vec::new(),
            more: BTreeSet::new(),
            lost: BTreeSet::new(),
            shown,
            beside_chat: None,
            on_top: None,
            last: None,
            in_a_row: 0,
            turn: 0,
        }
    }

    /// The person looks at this page now. What waits of the filter, of another Fonso's page or of another room isn't needed any more: that page
    /// begins anew when it's shown again. Whoever sweeps past ten Fonsos on a slow phone would otherwise get ten pages to draw
    /// first, and whoever types a name into the search of the share sheet one for each letter.
    pub fn show(&mut self, view: View, beside: Option<FonsoId>) {
        let beside = beside.map(View::Fonso);
        let is_of_one = |its: &View| {
            matches!(
                its,
                View::Filter
                    | View::Fonso(_)
                    | View::Details(_)
                    | View::Room(_)
                    | View::Share { .. }
            )
        };
        let is_needed =
            |its: &View| !is_of_one(its) || *its == view || beside.as_ref() == Some(its);
        self.batches.retain(|batch| is_needed(&batch.view));
        self.more.retain(is_needed);
        self.lost.retain(is_needed);
        self.shown = view;
        self.beside_chat = beside;
    }

    /// This page of a feature lies uppermost now, or none does.
    pub fn lies_on_top(&mut self, view: Option<View>) {
        self.on_top = view;
    }

    /// This page is closed. Whatever waits of it isn't needed any more, and the next one of its kind begins whole.
    pub fn forget(&mut self, view: &View) {
        self.batches.retain(|batch| batch.view != *view);
        self.more.remove(view);
        self.lost.remove(view);
    }

    pub fn ask(&mut self, question: Question) {
        self.questions.push_back(Given::Question(question));
    }

    /// The answer to this question isn't needed any more. One that the app hasn't fetched yet it never hears of, and then this is `true`.
    pub fn take_back(&mut self, number: QuestionNumber) -> bool {
        let is_it =
            |given: &Given| matches!(given, Given::Question(question) if question.number == number);
        let before = self.questions.len();
        self.questions.retain(|given| !is_it(given));
        let was_unheard = self.questions.len() < before;
        if !was_unheard {
            self.questions.push_back(Given::TakeBack(number));
        }
        was_unheard
    }

    /// These alerts are over.
    pub fn take_away(&mut self, gone: Vec<Gone>) {
        self.questions.push_back(Given::TakeAway(gone));
    }

    /// An alert of the app's own.
    pub fn alert(&mut self, show: Box<Show>, receipt: u64) {
        self.questions.push_back(Given::Alert { show, receipt });
    }

    /// The recorder has to do this.
    pub fn record(&mut self, order: RecorderOrder) {
        self.questions.push_back(Given::Recorder(order));
    }

    /// Android has to do this for a call. What takes the microphone or the camera away goes out before everything else that waits, but never
    /// before another order about calls.
    pub fn call(&mut self, order: CallOrder) {
        let is_of_calls = |given: &Given| matches!(given, Given::Call(_));
        let place = self.questions.iter().rposition(is_of_calls);
        self.questions
            .insert(place.map_or(0, |place| place + 1), Given::Call(order));
    }

    /// The app has to go there. Only the newest place counts.
    pub fn show_place(&mut self, place: Place) {
        self.questions
            .retain(|given| !matches!(given, Given::Show(_)));
        self.questions.push_back(Given::Show(place));
    }

    /// The same for a page of a feature that leads somewhere.
    pub fn go_to(&mut self, place: GoTo) {
        self.questions
            .retain(|given| !matches!(given, Given::GoTo(_)));
        self.questions.push_back(Given::GoTo(place));
    }

    pub fn adding_place(&mut self, life: u64, destination: Option<crate::AddingDestination>) {
        self.questions
            .retain(|given| !matches!(given, Given::AddingPlace { life: old, .. } if *old == life));
        self.questions
            .push_back(Given::AddingPlace { life, destination });
    }

    /// The same for a feature whose page opens by itself. A newer word of the same feature takes the place of an older one.
    pub fn calls(&mut self, feature: &'static str, what: Parcel) {
        let is_its =
            |given: &Given| matches!(given, Given::Opens { feature: its, .. } if *its == feature);
        self.questions.retain(|given| !is_its(given));
        self.questions.push_back(Given::Opens { feature, what });
    }

    pub fn reply(&mut self, reply: Reply) {
        self.replies.push_back(reply);
    }

    /// It goes out before everything else, because Kotlin has to do it before it takes anything of a new account.
    pub fn delete_the_old(&mut self, keys: Vec<String>) {
        let given = Given::DeleteTheOld { keys };
        if !self.questions.contains(&given) {
            self.questions.push_front(given);
        }
    }

    /// The account is over. What waits was about it, and nobody may see it any more. Only the replies stay true, and a call that Android
    /// still leads has to end.
    pub fn ends_with(&mut self, keys: Vec<String>) {
        let ends_a_call = |given: &Given| {
            let order = match given {
                Given::Call(order) => Some(order),
                _ => None,
            };
            matches!(order, Some(CallOrder::HangUp(_) | CallOrder::HangUpAll))
        };
        self.questions.retain(ends_a_call);
        self.batches.clear();
        self.delete_the_old(keys);
    }

    /// Whether a new batch of this page can wait. If not, the work loop hears of it when the one that waits was fetched.
    pub fn has_room(&mut self, view: &View) -> bool {
        let has_room = self.batches.iter().all(|batch| batch.view != *view);
        if !has_room {
            self.more.insert(view.clone());
        }
        has_room
    }

    pub fn add(&mut self, batch: Batch) {
        if self.lost.contains(&batch.view) {
            if !batch.is_whole() {
                // It was made before the work loop has heard of the loss. The whole page comes right after it.
                return;
            }
            self.lost.remove(&batch.view);
        }
        self.batches.push(batch);
    }

    /// The app has lost this page. What waits for it leads on from something that the app doesn't have.
    pub fn lose(&mut self, view: View) {
        self.batches.retain(|batch| batch.view != view);
        self.more.remove(&view);
        self.lost.insert(view);
    }

    pub fn batches_waiting(&self) -> Vec<View> {
        self.batches
            .iter()
            .map(|batch| batch.view.clone())
            .collect()
    }

    pub fn is_empty(&self) -> bool {
        self.batches.is_empty() && self.replies.is_empty() && self.questions.is_empty()
    }

    pub fn take_reply(&mut self) -> Option<Reply> {
        self.replies.pop_front()
    }

    /// The next thing, and whether the work loop has more for a page whose batch it was.
    pub fn take(&mut self) -> Option<(Given, bool)> {
        let first = RANKS.into_iter().find(|rank| self.waits(*rank))?;
        let mut rank = first;
        if self.last == Some(first) && self.in_a_row >= IN_A_ROW {
            let mut others = (1..=RANKS.len()).map(|step| RANKS[(self.turn + step) % RANKS.len()]);
            if let Some(other) = others.find(|rank| *rank != first && self.waits(*rank)) {
                rank = other;
                self.turn = rank as usize;
            }
        }
        self.in_a_row = if self.last == Some(rank) {
            self.in_a_row + 1
        } else {
            1
        };
        self.last = Some(rank);
        self.take_of(rank)
    }

    fn rank(&self, view: &View) -> Rank {
        match view {
            // The second one has the first rows of the bell.
            View::Bell | View::Account => Rank::NeedsPerson,
            View::App => Rank::InFront,
            view if *view == self.shown || self.on_top.as_ref() == Some(view) => Rank::InFront,
            view if self.beside_chat.as_ref() == Some(view) => Rank::InFront,
            View::Chat if self.beside_chat.is_some() => Rank::InFront,
            // They stand in the chat's message field.
            View::Commands if self.shown == View::Chat => Rank::InFront,
            // It lies over the page of the notes, and the document under it.
            View::Version | View::Document if self.shown == View::Notes => Rank::InFront,
            _ => Rank::Other,
        }
    }

    fn waits(&self, rank: Rank) -> bool {
        match rank {
            Rank::Reply => !self.replies.is_empty(),
            Rank::NeedsPerson if !self.questions.is_empty() => true,
            _ => (self.batches.iter()).any(|batch| self.rank(&batch.view) == rank),
        }
    }

    fn take_of(&mut self, rank: Rank) -> Option<(Given, bool)> {
        match rank {
            Rank::Reply => return Some((Given::Reply(self.take_reply()?), false)),
            Rank::NeedsPerson if !self.questions.is_empty() => {
                return Some((self.questions.pop_front()?, false));
            }
            _ => {}
        }
        let mut batches = self.batches.iter();
        let place = batches.position(|batch| self.rank(&batch.view) == rank)?;
        let batch = self.batches.remove(place);
        let has_more = self.more.remove(&batch.view);
        Some((Given::Batch(batch), has_more))
    }
}

#[cfg(test)]
mod tests {
    use phone_views::{BellFacts, HomeFacts, ListChange};

    use super::*;
    use crate::kotlin::{Ask, Content, End};

    fn page(view: View) -> Batch {
        let content = match view {
            View::Bell => Content::Bell(ListChange::Changes(Vec::new()), BellFacts::default()),
            _ => Content::Home(ListChange::Changes(Vec::new()), HomeFacts::default()),
        };
        Batch {
            view,
            revision: 1,
            content,
        }
    }

    fn question() -> Question {
        Question {
            number: 1,
            ask: Ask::UnwrapKeys(Vec::new()),
        }
    }

    const DONE: Reply = Reply {
        id: 1,
        end: End::Done,
    };

    #[test]
    fn a_question_that_is_taken_back_comes_only_if_it_has_gone_out() {
        let mut queue = Outgoing::new(View::Home);
        queue.ask(question());
        queue.take_back(1);
        assert!(queue.is_empty(), "the app has never heard of it");
        queue.ask(question());
        queue.take();
        queue.take_back(1);
        assert_eq!(queue.take(), Some((Given::TakeBack(1), false)));
    }

    /// What the queue gives, as one letter each: approvals and questions, replies, the page in front, others.
    fn order(queue: &mut Outgoing, refill: impl Fn(&mut Outgoing), count: usize) -> String {
        let mut given = String::new();
        while given.len() < count {
            let Some((next, _)) = queue.take() else { break };
            refill(queue);
            given.push(match next {
                Given::Reply(_) => 'R',
                Given::Batch(batch) if batch.view == View::Home => 'F',
                Given::Batch(batch) if batch.view != View::Bell => 'O',
                _ => 'A',
            });
        }
        given
    }

    #[test]
    fn the_most_important_comes_first() {
        let mut queue = Outgoing::new(View::Home);
        queue.add(page(View::Rooms));
        queue.add(page(View::Home));
        queue.reply(DONE);
        queue.add(page(View::Bell));
        assert_eq!(order(&mut queue, |_| {}, 9), "ARFO");
        // The same two pages when the person looks at the other one.
        queue.show(View::Rooms, None);
        queue.add(page(View::Home));
        queue.add(page(View::Rooms));
        assert_eq!(order(&mut queue, |_| {}, 9), "OF");
    }

    #[test]
    fn desk_board_and_chat_keep_their_rank_under_a_sheet() {
        let id = FonsoId::from("ada");
        let board = View::Fonso(id.clone());
        let mut queue = Outgoing::new(board.clone());
        queue.add(page(View::Home));
        queue.add(page(board.clone()));
        queue.show(View::Chat, Some(id.clone()));
        queue.add(page(View::Chat));
        queue.show(View::Bell, Some(id));
        queue.add(page(View::Bell));
        for expected in [View::Bell, board.clone(), View::Chat, View::Home] {
            let Some((Given::Batch(batch), _)) = queue.take() else {
                panic!("a queued page")
            };
            assert_eq!(batch.view, expected);
        }
        queue.add(page(board));
        queue.show(View::Bell, None);
        assert!(queue.is_empty());
    }

    #[test]
    fn after_four_of_one_kind_the_next_kind_gets_its_turn_and_none_waits_for_ever() {
        let mut queue = Outgoing::new(View::Home);
        (0..10).for_each(|_| queue.ask(question()));
        (0..2).for_each(|_| queue.reply(DONE));
        assert_eq!(order(&mut queue, |_| {}, 99), "AAAARAAAARAA");

        let refill = |queue: &mut Outgoing| {
            queue.ask(question());
            queue.reply(DONE);
            for view in [View::Home, View::Rooms] {
                if queue.has_room(&view) {
                    queue.add(page(view));
                }
            }
        };
        let mut queue = Outgoing::new(View::Home);
        refill(&mut queue);
        assert_eq!(order(&mut queue, refill, 20), "AAAARAAAAFAAAAOAAAAR");
    }

    #[test]
    fn what_waits_of_a_fonso_that_was_only_passed_goes() {
        let one = |fonso: &str| View::Fonso(fonso.into());
        let mut queue = Outgoing::new(one("ada"));
        queue.add(page(View::Home));
        queue.add(page(one("ada")));
        queue.lose(one("bo"));
        queue.show(one("bo"), None);
        assert_eq!(queue.batches_waiting(), [View::Home]);
        queue.add(page(one("bo")));
        assert_eq!(queue.batches_waiting(), [View::Home], "it was lost");
        // Shown again, it begins anew, so nothing of before counts.
        queue.show(View::Home, None);
        queue.show(one("bo"), None);
        queue.add(page(one("bo")));
        assert_eq!(queue.batches_waiting(), [View::Home, one("bo")]);
    }

    #[test]
    fn a_page_that_the_app_has_lost_comes_whole() {
        let mut queue = Outgoing::new(View::Home);
        queue.add(page(View::Home));
        assert!(!queue.has_room(&View::Home));
        queue.lose(View::Home);
        assert_eq!(queue.batches_waiting(), []);
        // This one crosses the news of the loss.
        queue.add(page(View::Home));
        assert_eq!(queue.batches_waiting(), []);
        let mut whole = page(View::Home);
        whole.content = Content::Home(ListChange::Fresh(Vec::new()), HomeFacts::default());
        queue.add(whole);
        queue.take();
        queue.add(page(View::Home));
        assert_eq!(queue.batches_waiting(), [View::Home]);
    }
}
