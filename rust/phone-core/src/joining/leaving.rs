//! Removing a computer from the phone, and signing out.
//!
//! **Nothing that the person has written goes before they were told,** except when the account itself has thrown the phone out. Then
//! they read afterwards how much it was. So a yes counts only for what the page has shown: just before it's carried out, the phone
//! looks once more, and when something has joined, the page names it and asks again.
//!
//! # Signing out, step by step
//!
//! | Step | On the storage afterwards | When the app ends here |
//! |---|---|---|
//! | the page asks | everything | nothing has happened |
//! | the driver takes the phone off the account; from here on nothing new goes out. A phone with an approval key asks the person for its signature | everything | the next start finds out that the phone was removed, or nothing has happened |
//! | the driver is dropped, and the loop waits until it's gone, because the store has to be free | everything | the same |
//! | a new, empty `sent.db` takes the place of the old one in one step | the reason and numbers | the phone is signed out |
//! | `cache.db`, `alerts.db` and the Fonsos' pictures are deleted | nothing | the next start deletes them |
//! | Kotlin deletes the alerts on the screen, the keys of the proof and the approval key | nothing | the next start says it once more, without the names |
//! | the core ends, and a new one begins | nothing | |
//!
//! There is a new core in the end instead of a tidied one. Nothing of the old account can stay in a page, a queue or a number,
//! because nothing stays.

use phone_devices::{Private, PromptFor, SignerError};
use phone_notes::{Document, Record};
use phone_store::{Error, ExactPairing, Field, Words, WrittenWords};
use phone_views::{ComputerKey, Millis, QuestionId, Whereabouts};

use super::said::{
    Beginning, Leaves, LeavingFacts, LeavingStep, LostAnswer, LostChange, LostDraft, LostNotes,
    OnLeaving, SignedOut, WhySignedOut, WouldBeLost,
};
use super::{AskedFor, Entrance};
use crate::app::Stage;
use crate::clock::Time;
use crate::devices::signed;
use crate::driver::{AccountEnd, AccountTrouble, LeavePreparationFailure, Leaving, Order};
use crate::kotlin::{Answer, Ask, CommandId, End, Note, Prompt, Refused};
use crate::storing::{Job, Rest, Unpaired, place_of_notes};
use crate::work::{Step, Work};

/// The driver says that it ends within a second and a half. After this time it never will, and the core gives up. The next one
/// begins again with what is true then.
const DRIVER_ENDS: Millis = 5_000;

/// Whether the phone is paired with a computer now.
#[derive(Clone, PartialEq)]
pub(crate) enum Pairing {
    None,
    /// The list of the pairings doesn't say it clearly. That isn't the same as none.
    Unclear,
    Is(ExactPairing),
}

/// The page that asks, and what the loop is just finding out for it.
pub(crate) struct LeavingNow {
    facts: LeavingFacts,
    /// The pairing shown in the question, not whichever one exists at confirmation time.
    pairing: Option<ExactPairing>,
    /// The losses have been read for the current question.
    is_shown: bool,
    /// The only storage reply this sheet is still waiting for.
    looks: Option<(u64, Looks)>,
    /// A registration already in progress must finish before the driver reads its key.
    waits_for_the_key: bool,
    review: Option<u64>,
    prepared: Option<Result<bool, LeavePreparationFailure>>,
    /// The removal handed to the driver, not a press still waiting for storage or registration.
    confirmation: Option<u64>,
    /// The press being checked, or a computer removal still being written to storage.
    reply: Option<CommandId>,
}

#[derive(Clone, Copy, PartialEq)]
enum Looks {
    ToAsk,
    AfterKey,
    Unpair,
    Remove(u64),
    Anyway,
}

impl LeavingNow {
    /// Nothing new may go out.
    fn is_under_way(&self) -> bool {
        self.facts.step == LeavingStep::UnderWay
    }
}

/// The phone doesn't belong to its account any more, and this core ends.
pub(crate) struct Ending {
    pub why: WhySignedOut,
    pub open: StillOpen,
    /// Until when the driver has to be gone. `None` when it is.
    pub driver_until: Option<Millis>,
}

/// What was open at the end, as far as only the core knows it. The storage knows the rest.
#[derive(Clone, Debug, Default)]
pub(crate) struct StillOpen {
    /// Posts and messages that surely haven't arrived.
    pub posts: u32,
    /// Posts, messages and approvals of which nobody knows whether they have.
    pub unsure: u32,
    /// Questions whose answer and unfinished command can still be matched by this core.
    pub answers: Vec<(QuestionId, CommandId)>,
    /// Voice messages that aren't text yet.
    pub recordings: u32,
}

impl Work {
    // What the person does

    pub(crate) fn leaves(&mut self, id: CommandId, step: OnLeaving, now: Time) {
        if let OnLeaving::Anyway(number) = step {
            let accepted = self.is_in_front()
                && self.leaving.as_ref().is_some_and(|sheet| {
                    sheet.facts.anyway == Some(number) && sheet.looks.is_none()
                });
            if !accepted {
                return self.reply(id, End::Refused(Refused::Changed));
            }
            let sheet = self.leaving.as_mut().expect("the offer belongs to a sheet");
            sheet.facts.anyway = None;
            sheet.reply = Some(id);
            self.flushes_leaving_notes(now);
            return self.looks_at_the_rest(Looks::Anyway);
        }
        if !self.is_leaving() {
            match step {
                OnLeaving::Ask if self.entrance.can_leave() => {
                    self.opens_leaving(Leaves::Phone, None, now);
                }
                OnLeaving::Keep if self.phone_sheet_is_open() => self.closes_leaving(),
                OnLeaving::Yes
                    if self.is_in_front()
                        && self.leaving.as_ref().is_some_and(|sheet| {
                            sheet.facts.what == Leaves::Phone
                                && sheet.is_shown
                                && sheet.looks.is_none()
                                && matches!(
                                    sheet.facts.step,
                                    LeavingStep::Refused(_) | LeavingStep::NotConfirmed
                                )
                        }) =>
                {
                    self.refreshes_phone_review(now)
                }
                _ => {}
            }
        }
        self.reply(id, End::Done);
    }

    pub(crate) fn removes_phone(&mut self, id: CommandId, review: u64, now: Time) {
        let accepted = self.is_in_front()
            && self.leaving.as_ref().is_some_and(|sheet| {
                sheet.looks.is_none() && sheet.is_shown
                    && matches!(sheet.facts.step, LeavingStep::Reviewed { review: n, .. } if n == review)
            });
        if !accepted {
            return self.reply(id, End::Refused(Refused::Changed));
        }
        self.leaving
            .as_mut()
            .expect("the review belongs to a sheet")
            .reply = Some(id);
        self.flushes_leaving_notes(now);
        self.looks_at_the_rest(Looks::Remove(review));
    }

    /// The same for one computer. The reply comes at once, except for a yes.
    pub(crate) fn unpairs(
        &mut self,
        id: CommandId,
        computer: &ComputerKey,
        step: OnLeaving,
        now: Time,
    ) {
        let goes = Leaves::Computer(computer.clone());
        let pairing = self.local_pairing(computer);
        if step != OnLeaving::Ask
            && self.leaving.as_ref().is_some_and(|it| {
                !it.is_under_way()
                    && it.reply.is_none()
                    && it.facts.what == goes
                    && it.pairing != pairing
            })
        {
            self.closes_leaving();
            return self.reply(id, End::Refused(Refused::Changed));
        }
        if pairing.is_none() {
            return self.reply(id, End::Refused(Refused::NotPaired));
        }
        if step == OnLeaving::Ask && self.removing.has_a_sheet() {
            // Both are about removing a computer, and the person would have two questions at once.
            return self.reply(id, End::Refused(Refused::NotNow));
        }
        if !self.is_leaving() {
            match step {
                OnLeaving::Ask => self.opens_leaving(goes, pairing, now),
                OnLeaving::Keep
                    if self
                        .leaving
                        .as_ref()
                        .is_some_and(|sheet| sheet.facts.what == goes) =>
                {
                    self.closes_leaving();
                }
                OnLeaving::Yes
                    if self.leaving.as_ref().is_some_and(|sheet| {
                        sheet.facts.what == goes && sheet.is_shown && sheet.looks.is_none()
                    }) =>
                {
                    self.leaving
                        .as_mut()
                        .expect("the losses belong to a sheet")
                        .reply = Some(id);
                    return self.looks_at_the_rest(Looks::Unpair);
                }
                _ => {}
            }
        }
        self.reply(id, End::Done);
    }

    fn local_pairing(&self, key: &ComputerKey) -> Option<ExactPairing> {
        let membership = &self.membership;
        if membership.computers.len() != membership.pairings.len() {
            return None;
        }
        let mut matches = membership
            .computers
            .iter()
            .zip(&membership.pairings)
            .filter(|(row, _)| &row.key == key);
        let (_, &number) = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
        Some(ExactPairing {
            file_name: self.file_name.clone(),
            computer: phone_store::public_key(key).ok()?,
            number,
        })
    }

    pub(crate) fn pairing_with(&self, key: &ComputerKey) -> Pairing {
        match self.local_pairing(key) {
            Some(pairing) => Pairing::Is(pairing),
            None if self.membership.computers.iter().all(|row| row.key != *key) => Pairing::None,
            None => Pairing::Unclear,
        }
    }

    fn opens_leaving(&mut self, what: Leaves, pairing: Option<ExactPairing>, now: Time) {
        let phone = what == Leaves::Phone;
        self.closes_leaving();
        if phone {
            self.removal_gives_way(now);
            self.adding_account_gone(now);
        }
        self.leaving = Some(LeavingNow {
            pairing,
            facts: LeavingFacts {
                what,
                lost: WouldBeLost::default(),
                step: if phone {
                    LeavingStep::Checking
                } else {
                    LeavingStep::Asks
                },
                anyway: None,
            },
            is_shown: false,
            looks: None,
            waits_for_the_key: false,
            review: None,
            prepared: None,
            confirmation: None,
            reply: None,
        });
        if !phone || self.is_in_front() {
            self.flushes_leaving_notes(now);
            self.looks_at_the_rest(Looks::ToAsk);
            if phone {
                self.prepares_phone_review();
            }
        }
    }

    pub(crate) fn flushes_leaving_notes(&mut self, now: Time) {
        // What was typed a moment ago has to reach storage before the losses are read.
        self.doing(|doing| doing.notes_are_written_now(now.now()));
        self.carry(now);
    }

    pub(crate) fn phone_sheet_is_open(&self) -> bool {
        self.leaving
            .as_ref()
            .is_some_and(|sheet| sheet.facts.what == Leaves::Phone)
    }

    fn closes_leaving(&mut self) {
        self.retires_phone_review();
        self.leaving = None;
    }

    /// This computer isn't paired any more, so nobody has to decide about removing it from the phone.
    pub(crate) fn closes_leaving_of(&mut self, computer: &ComputerKey) {
        let goes = Leaves::Computer(computer.clone());
        if self
            .leaving
            .as_ref()
            .is_some_and(|sheet| sheet.facts.what == goes && !sheet.is_under_way())
        {
            self.closes_leaving();
        }
    }

    /// The phone or a computer is just being taken off, so nothing new goes out.
    pub(crate) fn is_leaving(&self) -> bool {
        self.leaving.as_ref().is_some_and(LeavingNow::is_under_way) || self.ending.is_some()
    }

    /// What the person has said yes to and what is being carried out now.
    pub(crate) fn leaves_now(&self) -> Option<Leaves> {
        let leaving = self.leaving.as_ref().filter(|its| its.is_under_way());
        leaving.map(|its| its.facts.what.clone())
    }

    /// The page as it is now.
    pub(crate) fn look_at_leaving(&mut self) {
        let shown = self
            .leaving
            .as_ref()
            .filter(|its| its.is_shown || its.facts.what == Leaves::Phone)
            .map(|its| &its.facts);
        let facts = &mut self.page.change().leaving;
        if facts.as_ref() != shown {
            *facts = shown.cloned();
        }
    }

    // What would be lost

    /// The storage has said what isn't finished.
    pub(crate) fn rest_was_read(&mut self, number: u64, rest: Result<Rest, Error>, now: Time) {
        let Some(leaving) = &mut self.leaving else {
            return;
        };
        let Some((_, looks)) = leaving.looks.take_if(|(read, _)| *read == number) else {
            return;
        };
        let what = leaving.facts.what.clone();
        let reply = leaving.reply.take();
        let rest = match rest {
            Ok(rest) => rest,
            Err(error) => {
                match looks {
                    Looks::ToAsk | Looks::AfterKey | Looks::Remove(_) => self.closes_leaving(),
                    Looks::Anyway => self.offers_anyway(),
                    Looks::Unpair => {}
                }
                self.look_at(&error);
                return self.reply_to(reply, End::Refused(refused_by(&error)));
            }
        };
        let whereabouts = self.whereabouts_without(&what);
        let addition = rest.addition.clone();
        let lost = self.would_be_lost(&what, rest, &whereabouts);
        let Some(leaving) = &mut self.leaving else {
            return;
        };
        let has_more = matches!(looks, Looks::Unpair | Looks::Remove(_) | Looks::Anyway)
            && lost.has_more_than(&leaving.facts.lost);
        leaving.facts.lost = lost;
        leaving.is_shown = true;
        match looks {
            Looks::ToAsk => self.shows_phone_review(),
            Looks::AfterKey => self.prepares_phone_review(),
            Looks::Unpair if !has_more => {
                leaving.facts.step = LeavingStep::UnderWay;
                leaving.reply = reply;
                let pairing = leaving
                    .pairing
                    .clone()
                    .expect("only a paired computer can be removed");
                // Without this the computer would still join the account, although the person has just removed it.
                let wish =
                    self.wish_for(&phone_store::computer_key(pairing.computer), addition, now);
                self.job(Job::Unpair(
                    pairing,
                    whereabouts,
                    self.back_jobs.departs_enabled(),
                    wish,
                ));
            }
            Looks::Unpair => self.reply_to(reply, End::Refused(Refused::Changed)),
            Looks::Anyway if has_more => {
                self.offers_anyway();
                self.reply_to(reply, End::Refused(Refused::Changed));
            }
            Looks::Anyway => {
                self.ends(WhySignedOut::StillListed, now);
                self.reply_to(reply, End::Done);
            }
            Looks::Remove(_) if has_more => {
                self.retires_phone_review();
                if let Some(sheet) = &mut self.leaving {
                    sheet.facts.step = LeavingStep::Checking;
                }
                self.prepares_phone_review();
                self.reply_to(reply, End::Refused(Refused::Changed));
            }
            Looks::Remove(review) => {
                self.withdraw_one_attempt_taps(now);
                self.shared.revoke_content_reports();
                self.drops_what_isnt_signed(now);
                self.order(Order::ConfirmLeave(review));
                let sheet = self.leaving.as_mut().expect("the press belongs to a sheet");
                sheet.review = None;
                sheet.prepared = None;
                sheet.confirmation = Some(review);
                sheet.facts.step = LeavingStep::UnderWay;
                self.reply_to(reply, End::Done);
            }
        }
    }

    /// After each message. The registration has ended for which the leaving has waited. The storage is asked once more, and not only for
    /// what has joined: when it answers, it has kept the key, and the driver looks there which one has to sign.
    pub(crate) fn look_at_what_leaving_waits_for(&mut self) {
        if self.is_setting_up() {
            return;
        }
        if let Some(leaving) = &mut self.leaving
            && std::mem::take(&mut leaving.waits_for_the_key)
        {
            leaving.is_shown = false;
            self.looks_at_the_rest(Looks::AfterKey);
        }
    }

    fn next_leaving_number(&mut self) -> Option<u64> {
        self.leaving_number = self.leaving_number.checked_add(1)?;
        Some(self.leaving_number)
    }

    fn prepares_phone_review(&mut self) {
        if self.is_setting_up() {
            self.leaving
                .as_mut()
                .expect("there is a phone sheet")
                .waits_for_the_key = true;
            return;
        }
        let review = self
            .has_driver()
            .then(|| self.next_leaving_number())
            .flatten();
        let sheet = self.leaving.as_mut().expect("there is a phone sheet");
        sheet.review = review;
        if let Some(review) = review {
            self.order(Order::PrepareLeave(review));
        } else {
            sheet.prepared = Some(Err(LeavePreparationFailure::NotConfirmed));
            self.shows_phone_review();
        }
    }

    pub(crate) fn leave_prepared(
        &mut self,
        review: u64,
        prepared: Result<bool, LeavePreparationFailure>,
    ) {
        if let Some(sheet) = self
            .leaving
            .as_mut()
            .filter(|sheet| sheet.review == Some(review) && sheet.prepared.is_none())
        {
            sheet.prepared = Some(prepared);
            self.shows_phone_review();
        }
    }

    fn shows_phone_review(&mut self) {
        let Some(sheet) = &mut self.leaving else {
            return;
        };
        if sheet.facts.what != Leaves::Phone || !sheet.is_shown {
            return;
        }
        if sheet.facts.step == LeavingStep::Checking {
            sheet.facts.step = match &sheet.prepared {
                Some(Ok(warned)) => LeavingStep::Reviewed {
                    review: sheet.review.expect("a prepared removal has a number"),
                    warned: *warned,
                },
                Some(Err(LeavePreparationFailure::Refused(word))) if !self.uncertain_leave => {
                    LeavingStep::Refused(word.clone())
                }
                Some(Err(_)) => LeavingStep::NotConfirmed,
                None => return,
            };
        }
        self.offers_anyway();
    }

    fn offers_anyway(&mut self) {
        if self.is_in_front()
            && self.leaving.as_ref().is_some_and(|sheet| {
                sheet.facts.what == Leaves::Phone
                    && sheet.is_shown
                    && sheet.looks.is_none()
                    && sheet.facts.anyway.is_none()
                    && matches!(
                        sheet.facts.step,
                        LeavingStep::Refused(_) | LeavingStep::NotConfirmed
                    )
            })
        {
            let number = self.next_leaving_number();
            self.leaving
                .as_mut()
                .expect("there is a phone sheet")
                .facts
                .anyway = number;
        }
    }

    fn retires_phone_review(&mut self) {
        if let Some(sheet) = self
            .leaving
            .as_mut()
            .filter(|sheet| sheet.facts.what == Leaves::Phone)
        {
            sheet.facts.anyway = None;
            sheet.prepared = None;
            sheet.waits_for_the_key = false;
            sheet.looks = None;
            let (review, reply) = (sheet.review.take(), sheet.reply.take());
            if let Some(review) = review {
                self.order(Order::ForgetLeave(review));
            }
            self.reply_to(reply, End::Refused(Refused::Changed));
        }
    }

    fn refreshes_phone_review(&mut self, now: Time) {
        self.retires_phone_review();
        let sheet = self.leaving.as_mut().expect("there is a phone sheet");
        sheet.facts.step = LeavingStep::Checking;
        sheet.is_shown = false;
        if self.is_in_front() {
            self.flushes_leaving_notes(now);
            self.looks_at_the_rest(Looks::ToAsk);
            self.prepares_phone_review();
        }
    }

    pub(crate) fn phone_leaving_goes_back(&mut self) {
        if self.phone_sheet_is_open() && !self.is_leaving() {
            self.retires_phone_review();
            let sheet = self.leaving.as_mut().expect("there is a phone sheet");
            sheet.is_shown = false;
            if matches!(sheet.facts.step, LeavingStep::Reviewed { .. }) {
                sheet.facts.step = LeavingStep::Checking;
            }
        }
    }

    pub(crate) fn phone_leaving_returns(&mut self, now: Time) {
        if !self.phone_sheet_is_open() || self.is_leaving() {
            return;
        }
        let sheet = self.leaving.as_mut().expect("there is a phone sheet");
        sheet.is_shown = false;
        let checking = sheet.facts.step == LeavingStep::Checking;
        self.flushes_leaving_notes(now);
        self.looks_at_the_rest(Looks::ToAsk);
        if checking && !self.uncertain_leave {
            self.prepares_phone_review();
        } else if checking {
            self.leaving
                .as_mut()
                .expect("there is a phone sheet")
                .prepared = Some(Err(LeavePreparationFailure::NotConfirmed));
        }
    }

    // The signature

    /// The account lets the phone go only with a signature of the approval key.
    pub(crate) fn leaving_is_to_be_signed(
        &mut self,
        review: u64,
        Private(message): Private<Vec<u8>>,
    ) {
        let Some(key) = self
            .approval_key()
            .filter(|_| self.confirming_leave() == Some(review))
        else {
            // Nobody signs out. An answer is owed all the same, or the driver would wait for it.
            return self.signs_the_leaving(review, Err(SignerError::Failed));
        };
        // Two prompts would lie over each other.
        self.removal_gives_way(self.ran);
        let what = PromptFor::Leave;
        let what = Prompt::Account(what);
        let ask = Ask::SignApproval {
            key,
            what,
            words: None,
            message,
        };
        self.ask_for(AskedFor::LeavingSignature(review), ask);
    }

    pub(crate) fn leaving_was_signed(&mut self, review: u64, answer: Answer) {
        if self.confirming_leave() == Some(review) {
            self.signs_the_leaving(review, signed(answer));
        }
    }

    fn confirming_leave(&self) -> Option<u64> {
        self.leaving
            .as_ref()
            .and_then(|leaving| leaving.confirmation)
    }

    fn signs_the_leaving(&mut self, review: u64, end: Result<Vec<u8>, SignerError>) {
        self.order(Order::SignLeaving(review, Private(end)));
    }

    fn reply_to(&self, command: Option<CommandId>, end: End) {
        if let Some(id) = command {
            self.reply(id, end);
        }
    }

    pub(crate) fn whereabouts_without(&self, what: &Leaves) -> Whereabouts {
        match (what, &self.meeting) {
            (Leaves::Computer(computer), Some(meeting)) => meeting.whereabouts_without(computer),
            _ => Whereabouts::default(),
        }
    }

    pub(crate) fn would_be_lost(
        &self,
        what: &Leaves,
        rest: Rest,
        whereabouts: &Whereabouts,
    ) -> WouldBeLost {
        let goes = |computer: &ComputerKey| match what {
            Leaves::Phone => true,
            Leaves::Computer(its) => its == computer,
        };
        // Words for something that is on another paired computer by now stay on the phone.
        let is_lost = |written: &WrittenWords| {
            let on = match &written.words {
                Words::Draft(Field::Fonso(fonso)) => whereabouts.fonsos.get(fonso),
                Words::Draft(Field::Room(room)) => whereabouts.rooms.get(room),
                Words::Answer(question) => whereabouts.questions.get(question),
                Words::Notes { document, fonso } => {
                    place_of_notes(document, fonso.as_ref(), whereabouts)
                }
            };
            goes(&written.computer) && on.is_none_or(goes)
        };
        let posts = self.doing.as_ref().map(|its| its.unsent_posts());
        let messages = self.doing.as_ref().map(|its| its.unsent_messages());
        let changes = rest.changes.into_iter().filter_map(|line| {
            let kind = phone_changes::Kind::from_word(&line.kind)?;
            let is_its_own = line.computer.as_ref().map_or(*what == Leaves::Phone, goes);
            is_its_own.then_some(LostChange {
                computer: line.computer,
                kind,
            })
        });
        let mut lost = WouldBeLost {
            posts: posts.unwrap_or_default(),
            messages: messages.unwrap_or_default(),
            changes: changes.collect(),
            recordings: self.unheard(match what {
                Leaves::Phone => None,
                Leaves::Computer(computer) => Some(computer),
            }),
            approvals: (self.doing.as_ref()).map_or(0, |its| its.yeses_on_their_way(goes)),
            ..WouldBeLost::default()
        };
        lost.posts.retain(|post| goes(&post.computer));
        // One to a Fonso that is somewhere else, or nobody knows where, stays on the phone.
        (lost.messages).retain(|message| {
            *what == Leaves::Phone || message.computer.as_ref().is_some_and(goes)
        });
        for written in rest.words.into_iter().filter(is_lost) {
            let computer = written.computer;
            match written.words {
                Words::Draft(field) => lost.drafts.push(LostDraft {
                    computer,
                    files: rest.files.get(&field).copied().unwrap_or_default(),
                    field,
                    words: Beginning::of(&written.text.unwrap_or_default()),
                }),
                Words::Answer(question) => lost.answers.push(LostAnswer { computer, question }),
                Words::Notes { document, fonso } => {
                    let record = Record::new(written.notes.unwrap_or_default());
                    // One that this version can't read is lost all the same.
                    let unsent = record.unsent().unwrap_or_default();
                    lost.notes.push(LostNotes {
                        computer,
                        document: Document::from_key(&document),
                        fonso,
                        drafts: unsent.drafts,
                        on_their_way: unsent.on_their_way,
                    });
                }
            }
        }
        lost
    }

    // Removing one computer

    /// The computer is gone from the storage, with its words. The driver has to hear it, or it would take the same computer for a
    /// known one when it's paired again. It then tells who is still paired.
    pub(crate) fn was_unpaired(&mut self, unpaired: Result<Unpaired, Error>, now: Time) {
        let reply = self.leaving.as_mut().and_then(|its| its.reply.take());
        if unpaired.is_err() {
            self.wish_was_stored(false, now);
        }
        match unpaired {
            Ok(Unpaired {
                membership,
                alerts,
                departure_until,
            }) => {
                self.has_departure_readiness(departure_until);
                self.alerts_are_over(alerts);
                if let Some(pairing) = self.leaving.as_ref().and_then(|it| it.pairing.as_ref())
                    && let Some(meeting) = &mut self.meeting
                {
                    meeting.pairing_ended(pairing);
                }
                self.leaving = None;
                self.reply_to(reply, End::Done);
                self.wish_was_stored(true, now);
                if self.has_driver() {
                    self.order(Order::MembersChanged);
                } else {
                    self.join(membership, now);
                }
            }
            Err(Error::OldEdition) => {
                self.leaving = None;
                self.reply_to(reply, End::Refused(Refused::Changed));
                if self.has_driver() {
                    self.order(Order::MembersChanged);
                }
            }
            Err(error) => {
                if let Some(leaving) = &mut self.leaving {
                    leaving.facts.step = LeavingStep::Asks;
                }
                self.look_at(&error);
                self.reply_to(reply, End::Refused(refused_by(&error)));
            }
        }
    }

    // Signing out

    /// What the account's service has said to it.
    pub(crate) fn left(&mut self, review: u64, end: Leaving, now: Time) {
        let Some(leaving) = self
            .leaving
            .as_mut()
            .filter(|leaving| leaving.confirmation == Some(review))
        else {
            return;
        };
        leaving.confirmation = None;
        self.take_back_all(|asked| *asked == AskedFor::LeavingSignature(review));
        let step = match end {
            Leaving::Gone => return self.ends(WhySignedOut::ByThePerson, now),
            Leaving::NotConfirmed => {
                self.uncertain_leave = true;
                LeavingStep::NotConfirmed
            }
            _ if self.uncertain_leave => LeavingStep::NotConfirmed,
            Leaving::Cancelled | Leaving::Stale => return self.refreshes_phone_review(now),
            Leaving::Refused(word) => LeavingStep::Refused(word),
        };
        self.leaving
            .as_mut()
            .expect("the confirmation belongs to a sheet")
            .facts
            .step = step;
        self.offers_anyway();
    }

    /// The account doesn't have this phone any more. Nobody is asked, because there's nothing left to decide.
    pub(crate) fn account_has_ended(&mut self, end: AccountEnd, now: Time) {
        let why = match end {
            // The person has just taken the phone off themselves. The connection to the account can hear it before the answer comes,
            // or after an answer that got lost.
            AccountEnd::DeviceRemoved if self.wants_to_leave() => WhySignedOut::ByThePerson,
            AccountEnd::DeviceRemoved => WhySignedOut::DeviceRemoved,
            AccountEnd::AccountDeleted => WhySignedOut::AccountDeleted,
            // Somebody who can't be believed mustn't be able to empty a phone.
            AccountEnd::OtherKey => {
                self.page.change().account_trouble = Some(AccountTrouble::OtherKey);
                return;
            }
        };
        self.ends(why, now);
    }

    /// The person has said yes to signing out, and the account may have carried it out.
    fn wants_to_leave(&self) -> bool {
        self.uncertain_leave || self.confirming_leave().is_some()
    }

    /// From here on there is no way back. The driver goes first, because it works with the store.
    fn ends(&mut self, why: WhySignedOut, now: Time) {
        if self.ending.is_some() {
            return;
        }
        self.removal_is_over(now);
        self.adding_account_gone(now);
        self.notices_end();
        self.shared.revoke_content_reports();
        self.note(Note::SignsOut(why));
        let open = self.still_open();
        let has_driver = self.has_driver();
        self.ending = Some(Ending {
            why,
            open,
            driver_until: has_driver.then(|| now.steady.saturating_add(DRIVER_ENDS)),
        });
        self.withdraw_one_attempt_taps(now);
        self.hand_over_feature_changes(now);
        self.take_back_all(|_| true);
        self.calls_are_over(now);
        self.closes_leaving();
        // With the first one goes the driver.
        self.meeting = None;
        self.doing = None;
        // The storage empties the folder once more when nobody can write into it any longer.
        self.papers.documenting.signs_out(now.now());
        self.entrance = Entrance::default();
        self.forget_the_devices(now);
        for (command, _) in std::mem::take(&mut self.waiting) {
            self.reply(command.id, End::NotSent);
        }
        let facts = self.page.change();
        facts.joining = None;
        facts.offer = None;
        facts.unfinished = Vec::new();
        facts.account_computers = None;
        facts.leaving = None;
        facts.stage = Stage::Starting;
        self.step = Step::StartOver;
        self.failures = 0;
        if !has_driver {
            self.try_step();
        }
    }

    fn withdraw_one_attempt_taps(&mut self, now: Time) {
        // A deposit can have reached the driver without leaving. Don't let it go during sign-out.
        for number in self.features.take_one_attempt_taps() {
            self.withdraw_feature_tap(number, now);
        }
    }

    fn still_open(&self) -> StillOpen {
        let mut open = StillOpen {
            recordings: count(self.unheard(None)),
            ..StillOpen::default()
        };
        if let Some(doing) = &self.doing {
            open.answers = doing.answers_on_their_way();
            let posts = doing.unsent_posts().into_iter();
            let messages = doing.unsent_messages().into_iter();
            let (unsure, lost): (Vec<bool>, Vec<bool>) = (posts.map(|its| its.may_have_arrived))
                .chain(messages.map(|its| its.may_have_arrived))
                .partition(|may_have_arrived| *may_have_arrived);
            open.posts = count(lost.len());
            open.unsure = count(unsure.len() + doing.yeses_on_their_way(|_| true));
        }
        open
    }

    fn looks_at_the_rest(&mut self, for_what: Looks) {
        // A reply from a closed sheet or a superseded read can never answer the current question.
        self.leaving_read = self
            .leaving_read
            .checked_add(1)
            .expect("loss read numbers exhausted");
        self.leaving
            .as_mut()
            .expect("losses are read for a sheet")
            .looks = Some((self.leaving_read, for_what));
        let answers = self
            .doing
            .as_ref()
            .map_or_else(Vec::new, crate::doing::Doing::answers_on_their_way);
        let what = self.leaving.as_ref().map(|sheet| &sheet.facts.what);
        let computer = match what {
            Some(Leaves::Computer(key)) => Some(key.clone()),
            _ => None,
        };
        let account = self.approval_account().map(str::to_owned);
        let computer = account.zip(computer);
        self.job(Job::LookAtTheRest(self.leaving_read, answers, computer));
    }

    /// The driver is gone. That's an accident unless it was dropped.
    pub(crate) fn driver_is_gone(&mut self) {
        let ending = self.ending.as_mut();
        if ending.and_then(|its| its.driver_until.take()).is_none() {
            panic!("the driver has died");
        }
        self.nobody_departs_any_more();
        self.try_step();
    }

    pub(crate) fn driver_must_be_gone(&self, now: Time) {
        let until = self.ending.as_ref().and_then(|its| its.driver_until);
        assert!(
            until.is_none_or(|until| now.steady < until),
            "the driver doesn't end"
        );
    }

    /// The new, empty store is there, and nothing of the old one is left but what Kotlin has.
    pub(crate) fn has_started_over(&mut self, over: Result<Vec<String>, Error>, now: Time) {
        match over {
            Ok(keys) => {
                self.shared.start_over(keys);
                // Behind it, because what waited until now is thrown away with that.
                let nobody = self.sharing.nobody_is_left();
                self.shared.tell(nobody);
            }
            Err(error) => {
                self.note(Note::Store(error.clone()));
                self.page.change().storage_full = error == Error::Full;
                self.failed(crate::app::Closed::of(&error), now);
            }
        }
    }
}

/// What the sign-in page says afterwards, with what was still open.
pub(crate) fn signed_out(why: WhySignedOut, open: StillOpen, rest: &Rest) -> SignedOut {
    let answers = (rest.words.iter()).filter(|it| matches!(it.words, Words::Answer(_)));
    let answers = answers.count();
    let notes = (rest.words.iter()).filter(|it| matches!(it.words, Words::Notes { .. }));
    let documents = notes.clone().count();
    let notes = notes.filter_map(|it| Record::new(it.notes.clone()?).unsent());
    let (draft_notes, traveling) = notes.fold((0, 0), |(drafts, traveling), unsent| {
        let on = unsent.on_their_way;
        (
            drafts + unsent.drafts.notes,
            traveling + on.notes + on.answers + on.marks,
        )
    });
    SignedOut {
        why,
        posts: open.posts,
        changes: count(rest.changes.len())
            .saturating_add(open.unsure)
            .saturating_add(count(traveling)),
        answers: count(answers),
        drafts: count(rest.words.len() - answers - documents),
        notes: count(draft_notes),
        recordings: open.recordings,
    }
}

fn count(many: usize) -> u32 {
    u32::try_from(many).unwrap_or(u32::MAX)
}

fn refused_by(error: &Error) -> Refused {
    match error {
        Error::Full => Refused::StorageFull,
        _ => Refused::Storage,
    }
}
