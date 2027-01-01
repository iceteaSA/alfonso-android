//! Single readings for which somebody waits. Three crates ask for them, and one table says whose each is.

use std::collections::BTreeMap;

use phone_changes::{Answer, LookId};
use phone_documents::Rank;
use phone_feature::{Offer, Offers};
use phone_notes::{CallId, Document, ReviewId, SetNumber};
use phone_permissions::{Prepare, PrepareId};
use phone_question::{ReadEnd, ReadingId};
use phone_views::{ComputerKey, Millis, Now, QuestionId};
use phone_wire::services::CALLOSUM;
use phone_wire::{COMPUTER_PAGE_READ, CONSENT_KEY_STATUS};

use super::{Do, Doing, Number};
use crate::alerts::From;
use crate::calls::{self, Call};
use crate::driver::{LookNumber, Order, SessionId};
use crate::meeting::{Meeting, PairingPage, StatusSource};
use crate::pages::PageNumber;
use crate::signing::Run;
use crate::storing::Job;

/// Whose a look is.
enum Whose {
    /// It finds out what became of a tap.
    Tap(LookId),
    Question(QuestionId, ReadingId),
    /// A paper of the notes.
    Notes(Document, CallId),
    /// A review whose document is looked for.
    Review(ReviewId, ComputerKey),
    /// A question whose answer had notes with it, to find out whether it was recorded.
    Answered(Document, SetNumber),
    /// A piece of an earlier version of a document: the page, the version, and where the piece begins.
    Copy(PageNumber, (u64, u64)),
    /// An approval, its computer, and when the look went out.
    Card(phone_approval::ReadId, Option<Number>, Millis),
    /// Names needed by a spending card, from this pairing's lists.
    Spending(ComputerKey, Number, super::spending::NamesOf),
    /// The text that has to be read before a yes to the open approval.
    Text(phone_approval::TextId),
    /// Whether a computer has the approval key.
    Key(Number, Run, Option<StatusSource>),
    PairingPage(From),
    /// Whether it has the second one.
    SecondKey(Number, Run),
    /// What there is to know of a chat beside its messages.
    Details(chat_outbox::Address),
    /// A name on the open page of a proposal.
    Name,
    /// What the person signs on the page of the permissions.
    Preparation(PrepareId, ComputerKey),
}

/// A computer asks each module that has a row in the question, and one of them can take a while.
const PREPARES: Millis = 30_000;

#[derive(Default)]
pub(super) struct Looks {
    last: u64,
    open: BTreeMap<LookNumber, Whose>,
}

impl Doing {
    pub(super) fn look_for_spending_names(
        &mut self,
        computer: ComputerKey,
        which: super::spending::NamesOf,
        call: Call,
        time: Millis,
    ) {
        if let Some(pairing) = self.number_of(&computer) {
            self.look(
                Whose::Spending(computer.clone(), pairing, which),
                computer,
                call,
                time,
            );
        }
    }

    fn look(
        &mut self,
        whose: Whose,
        computer: phone_views::ComputerKey,
        call: Call,
        time: Millis,
    ) -> LookNumber {
        let look = self.remember_look(whose);
        self.act(Do::Order(Order::Look {
            look,
            computer,
            call,
            time,
        }));
        look
    }

    fn remember_look(&mut self, whose: Whose) -> LookNumber {
        let look = self.next_look();
        self.looks.open.insert(look, whose);
        look
    }

    pub(crate) fn next_look(&mut self) -> LookNumber {
        self.looks.last += 1;
        LookNumber(self.looks.last)
    }

    pub(super) fn look_for_a_tap(
        &mut self,
        id: LookId,
        computer: phone_views::ComputerKey,
        call: Call,
        time: Millis,
    ) {
        self.look(Whose::Tap(id), computer, call, time);
    }

    pub(super) fn look_for_a_question(
        &mut self,
        question: QuestionId,
        reading: ReadingId,
        computer: phone_views::ComputerKey,
        call: Call,
        time: Millis,
    ) {
        // The page asks once at a time. An older reading isn't needed any more.
        let is_older = |whose: &Whose| matches!(whose, Whose::Question(its, _) if *its == question);
        let older = self.looks.open.iter().find(|(_, whose)| is_older(whose));
        if let Some(older) = older.map(|(number, _)| *number) {
            self.looks.open.remove(&older);
            self.act(Do::Order(Order::ForgetLook(older)));
        }
        self.look(Whose::Question(question, reading), computer, call, time);
    }

    pub(super) fn look_for_an_approval(
        &mut self,
        id: phone_approval::ReadId,
        computer: phone_views::ComputerKey,
        call: Call,
        time: Millis,
        now: Now,
    ) {
        let number = self.number_of(&computer);
        self.look(Whose::Card(id, number, now.steady), computer, call, time);
    }

    /// Opens the text of the open approval. Only the last opening counts, so an older one isn't waited for any more.
    pub(super) fn look_for_a_text(
        &mut self,
        id: phone_approval::TextId,
        computer: phone_views::ComputerKey,
        call: Call,
        time: Millis,
    ) {
        let mut open = self.looks.open.iter();
        let older = open.find(|(_, whose)| matches!(whose, Whose::Text(_)));
        if let Some(older) = older.map(|(number, _)| *number) {
            self.looks.open.remove(&older);
            self.act(Do::Order(Order::ForgetLook(older)));
        }
        self.look(Whose::Text(id), computer, call, time);
    }

    pub(super) fn look_for_the_key(
        &mut self,
        number: Number,
        run: Run,
        computer: phone_views::ComputerKey,
        call: Call,
        time: Millis,
    ) {
        self.look(Whose::Key(number, run, None), computer, call, time);
    }

    pub fn scope_key_look(&mut self, look: LookNumber, meeting: &Meeting) {
        if let Some(Whose::Key(number, _, from)) = self.looks.open.get_mut(&look) {
            *from = meeting.status_source(*number);
        }
    }

    pub(crate) fn look_for_pairing_pages(
        &mut self,
        meeting: &mut Meeting,
        offers_of: impl Fn(SessionId) -> Offers,
    ) {
        let signers = self.signers();
        let pages = meeting.pairing_pages(signers.own_device(), |number, session| {
            let offers = offers_of(session);
            offers.of(CALLOSUM, COMPUTER_PAGE_READ) == Offer::Yes
                && signers.status_needs_fallback(
                    number,
                    offers.of(CALLOSUM, CONSENT_KEY_STATUS) == Offer::No,
                )
        });
        for page in pages {
            match page {
                PairingPage::Check(from, pairing) => {
                    self.act(Do::Job(Job::CheckPairingBinding(from, pairing)))
                }
                PairingPage::Look(from) => {
                    let computer = from.computer.clone();
                    let session = from.session;
                    let look = self.remember_look(Whose::PairingPage(from));
                    self.act(Do::Order(Order::LookInSession {
                        look,
                        computer,
                        session,
                        call: Call {
                            service: CALLOSUM,
                            operation: COMPUTER_PAGE_READ,
                            params: "{}".to_owned(),
                        },
                        time: super::signing::LOOK,
                    }));
                }
            }
        }
    }

    pub(super) fn look_for_the_second_key(
        &mut self,
        number: Number,
        run: Run,
        computer: phone_views::ComputerKey,
        call: Call,
        time: Millis,
    ) {
        self.look(Whose::SecondKey(number, run), computer, call, time);
    }

    pub(super) fn look_for_notes(
        &mut self,
        document: Document,
        number: CallId,
        computer: ComputerKey,
        call: Call,
        time: Millis,
    ) {
        self.look(Whose::Notes(document, number), computer, call, time);
    }

    pub(super) fn look_for_a_review(
        &mut self,
        review: ReviewId,
        computer: ComputerKey,
        call: Call,
        time: Millis,
    ) {
        let whose = Whose::Review(review, computer.clone());
        self.look(whose, computer, call, time);
    }

    pub(super) fn look_for_an_answered_question(
        &mut self,
        document: Document,
        number: SetNumber,
        computer: ComputerKey,
        call: Call,
        time: Millis,
    ) {
        self.look(Whose::Answered(document, number), computer, call, time);
    }

    pub(super) fn look_for_a_copy(
        &mut self,
        page: PageNumber,
        place: (u64, u64),
        computer: ComputerKey,
        call: Call,
        time: Millis,
    ) {
        self.look(Whose::Copy(page, place), computer, call, time);
    }

    /// With a rank it isn't as urgent as a look, and waits for its turn.
    pub(super) fn look_for_the_details(
        &mut self,
        chat: chat_outbox::Address,
        rank: Option<Rank>,
        call: Call,
        time: Millis,
    ) -> LookNumber {
        let computer = chat.computer.as_str().into();
        let Some(rank) = rank else {
            return self.look(Whose::Details(chat), computer, call, time);
        };
        self.looks.last += 1;
        let look = LookNumber(self.looks.last);
        self.looks.open.insert(look, Whose::Details(chat));
        self.act(Do::Order(Order::Fetch {
            look,
            computer,
            call,
            time,
            rank,
        }));
        look
    }

    pub(super) fn look_for_a_name(
        &mut self,
        computer: ComputerKey,
        call: Call,
        time: Millis,
    ) -> LookNumber {
        self.look(Whose::Name, computer, call, time)
    }

    pub(super) fn forget_look_of_a_name(&mut self, look: LookNumber) {
        self.looks.open.remove(&look);
    }

    /// Only the last one counts, because only one thing is signed at a time.
    pub(super) fn look_for_a_preparation(&mut self, prepare: Prepare) {
        let mut open = self.looks.open.iter();
        let older = open.find(|(_, whose)| matches!(whose, Whose::Preparation(..)));
        if let Some(older) = older.map(|(number, _)| *number) {
            self.looks.open.remove(&older);
            self.act(Do::Order(Order::ForgetLook(older)));
        }
        let Prepare {
            id,
            computer,
            params,
        } = prepare;
        let whose = Whose::Preparation(id, computer.clone());
        self.look(
            whose,
            computer,
            calls::prepare_permissions(params),
            PREPARES,
        );
    }

    pub(super) fn forget_look_of_a_tap(&mut self, id: LookId) {
        let is_it = |whose: &Whose| matches!(whose, Whose::Tap(its) if *its == id);
        let look = self.looks.open.iter().find(|(_, whose)| is_it(whose));
        if let Some(look) = look.map(|(number, _)| *number) {
            self.looks.open.remove(&look);
            self.act(Do::Order(Order::ForgetLook(look)));
        }
    }

    /// The answer to a look, or that there is none.
    pub fn looked(
        &mut self,
        look: LookNumber,
        answer: Option<Answer>,
        source: Option<(&mut Meeting, SessionId)>,
        now: Now,
    ) {
        // One that was forgotten may cross the order on its way.
        match self.looks.open.remove(&look) {
            None => {}
            Some(Whose::Tap(id)) => {
                let event = phone_changes::Event::Looked(id, answer.clone());
                self.tell_changes_of_a_look(event, answer, now);
            }
            Some(Whose::Question(question, reading)) => {
                let end = match answer {
                    Some(Answer::Body(body)) => ReadEnd::Answered(body),
                    Some(Answer::Refused { .. }) | None => ReadEnd::Failed,
                };
                self.question_was_read(&question, reading, end, now);
            }
            Some(Whose::Notes(document, call)) => {
                self.notes_were_looked_at(&document, call, answer, now);
            }
            Some(Whose::Review(review, computer)) => {
                self.review_was_asked(&review, computer, answer, now);
            }
            Some(Whose::Answered(document, number)) => {
                self.answered_question_was_read(&document, &number, answer, now);
            }
            Some(Whose::Copy(page, place)) => self.copy_has_come(page, place, answer),
            Some(Whose::Card(id, number, asked)) => {
                if let Some(number) = number {
                    self.answer_says_the_time(number, answer.as_ref(), asked, now);
                }
                self.approval_was_read(id, asked, answer, now);
            }
            Some(Whose::Text(id)) => self.text_was_opened(id, answer, now),
            Some(Whose::Spending(computer, pairing, which)) => {
                self.spending_names_were_read(computer, pairing, which, look, answer)
            }
            Some(Whose::Key(number, run, from)) => {
                let capture = source.zip(from).and_then(|((meeting, session), status)| {
                    (session == status.from.session).then_some((meeting, status))
                });
                self.key_was_looked_for(number, run, answer, capture, now);
            }
            Some(Whose::PairingPage(from)) => {
                if let (Some((meeting, session)), Some(Answer::Body(bytes))) = (source, answer)
                    && session == from.session
                    && let Some((pairing, remote_id)) =
                        meeting.capture_pairing_page(from, &bytes, self.signers().own_device())
                {
                    self.act(Do::Job(Job::KeepPairingBinding(pairing, remote_id)));
                }
            }
            Some(Whose::SecondKey(number, run)) => {
                self.second_key_was_looked_for(number, run, answer, now);
            }
            Some(Whose::Details(chat)) => self.details_were_read(look, chat, answer, now),
            Some(Whose::Name) => self.name_was_read(look, answer),
            Some(Whose::Preparation(id, computer)) => {
                self.act(Do::Prepared(id, computer, answer));
            }
        }
    }
}
