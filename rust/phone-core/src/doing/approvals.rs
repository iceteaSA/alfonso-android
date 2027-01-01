//! The page of the open approval, and the check of the person.
//!
//! **Nothing here makes a yes.** One leaves the machine only after a tap on its page, and behind a check only after Android
//! has said that it's the person. What stands here can only stop one: when the phone was locked meanwhile, or when its ten
//! seconds are over.

use std::collections::BTreeSet;
use std::sync::Arc;

use phone_approval::{
    Action, AnswerId, Answered, Approval, By, CheckId, Checked, Event, Kind as ApprovalSort,
    Listed, Names, OpenedText, Opening, Page, Reading, SignsFor, State, TextEnd, TextId, TextIs,
    Who,
};
use phone_changes::{Answer, Approve, Tap};
use phone_views::{ApprovalKey, ComputerKey, Face, FonsoId, Json, Millis, NeedsKey, Now};
use serde_json::Value;
use serde_json::value::RawValue;

use super::ends::{age, end_for_an_approval, signed};
use super::facts::Number;
use super::spending::NamesOf;
use super::taps::{Owner, PageTap};
use super::{Do, Doing, SeenApprovals, SeenComputer, SignFor};
use crate::calls::{APPROVAL_DRAWS, Call};
use crate::driver::LookNumber;
use crate::kotlin::{Ask, Note, PhoneSpeech, Refused, SigningNote};
use crate::pages::PageNumber;

/// A reading of a card gets so long.
const READING: Millis = 30_000;

pub(super) struct Approvals {
    speech: PhoneSpeech,
    /// One for the whole life of the core, because its numbers keep an old tap from a new page.
    machine: Approval,
    /// This phone's fingerprint, by which a computer names it in an answered approval. Without it, an approval that was answered
    /// here can be shown as answered on another device.
    own_device: Option<String>,
    open: Option<OpenCard>,
    pub(super) spending_names: super::spending::NamedSpending,
    app_proofs: std::collections::BTreeMap<ComputerKey, phone_approval::AppProof>,
    /// Android checks the person for this.
    check: Option<CheckId>,
    /// The answers without an end.
    answers: Vec<SentAnswer>,
    /// The page as it was at the last look.
    page: Option<Page>,
    /// The face of the Fonso that asks on it.
    pub face: Face,
    /// The text that has to be read, as long as the page names it. It's nowhere else: not in the store and not in the record.
    text: Option<Arc<OpenedText>>,
    /// The screen doesn't have it yet.
    text_is_new: bool,
    /// What stood in the card and isn't known, as it was noted last.
    unknown: Vec<String>,
    pub has_news: bool,
}

struct OpenCard {
    number: PageNumber,
    /// What the page was opened with. It stays when a newer card takes over the page.
    opened: ApprovalKey,
    key: ApprovalKey,
    /// The round of the card that came last.
    round: i64,
    /// What the machine was told last of the list and the names.
    seen: Option<SeenApprovals>,
    names: Names,
    /// The card has a page of its own, and that is being opened.
    is_elsewhere: bool,
    /// The last answer was stopped because its computer said it no longer knows the phone.
    computer_refuses_phone: bool,
}

struct SentAnswer {
    number: AnswerId,
    key: ApprovalKey,
    /// Android has checked the person for it.
    is_behind_a_check: bool,
    is_sealed: bool,
    /// Notices that the card has ended. Before sending they may veto the answer; after it is sent they normally wait for its reply.
    news: Vec<phone_approval::Came>,
}

impl Approvals {
    pub fn new(now: Now) -> Self {
        Self {
            speech: PhoneSpeech::default(),
            machine: Approval::with_draws(of_approval(now), APPROVAL_DRAWS),
            own_device: None,
            open: None,
            spending_names: Default::default(),
            app_proofs: std::collections::BTreeMap::new(),
            check: None,
            answers: Vec::new(),
            page: None,
            face: Face::default(),
            text: None,
            text_is_new: false,
            unknown: Vec::new(),
            has_news: false,
        }
    }

    /// The Fonso that asks on the open page, or for which its worker asks.
    pub fn asker(&self) -> Option<FonsoId> {
        let (_, page) = self.page()?;
        match page.who.as_ref()? {
            Who::Fonso(fonso) | Who::Worker { of: fonso, .. } => Some(fonso.id.as_str().into()),
            Who::QuickSession { .. } | Who::Program(_) | Who::NotNamed => None,
        }
    }

    pub fn wanted(&self) -> Option<ComputerKey> {
        self.open.as_ref().map(|open| open.key.computer.clone())
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.machine.wake_at()
    }

    pub fn number(&self) -> Option<PageNumber> {
        self.open.as_ref().map(|open| open.number)
    }

    pub fn page(&self) -> Option<(PageNumber, &Page)> {
        Some((self.number()?, self.page.as_ref()?))
    }

    /// The original page and the card it came from. The card supplies display words only.
    pub(super) fn reading(&self) -> Option<phone_approval::PageReading<'_>> {
        self.machine.reading()
    }

    /// The card with which the open page was opened. It's known before anything has been read, and whatever becomes of the card.
    pub fn opened(&self) -> Option<&ApprovalKey> {
        self.open.as_ref().map(|open| &open.opened)
    }

    pub fn computer_refuses_phone(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|open| open.computer_refuses_phone)
    }

    /// The text of the open page, for a screen that doesn't have it. The page only names it, so that it doesn't cross to the
    /// screen again with every change.
    pub fn take_text(&mut self) -> Option<Arc<OpenedText>> {
        let is_new = std::mem::take(&mut self.text_is_new);
        self.text.clone().filter(|_| is_new)
    }

    /// The screen has lost the page, and the text with it.
    pub fn starts_over(&mut self) {
        self.has_news = true;
        self.text_is_new = true;
    }

    /// Nobody needs a text that the page doesn't name any more.
    fn drops_an_old_text(&mut self) {
        let text = self.page.as_ref().and_then(|page| page.text.as_ref());
        let named = text.and_then(|text| match text.is {
            TextIs::Here { text, .. } => Some(text),
            TextIs::Opening | TextIs::Failed | TextIs::NotOnThisPhone => None,
        });
        self.text.take_if(|text| Some(text.number) != named);
    }

    pub fn is_checking(&self) -> bool {
        self.check.is_some()
    }

    /// Whether a yes on the open page is being signed.
    pub fn is_signing(&self) -> bool {
        let page = self.page.as_ref();
        page.is_some_and(|page| matches!(page.state, State::Signing { .. }))
    }

    /// The open card, if it's about changed settings. Their asker files a new card with each further change, and each comes with an
    /// alert, although the page goes over to it by itself.
    pub fn open_settings(&self) -> Option<&ApprovalKey> {
        let (_, page) = self.page()?;
        let is_it = page.what.as_ref()?.kind == ApprovalSort::Settings;
        self.open.as_ref().filter(|_| is_it).map(|open| &open.key)
    }

    /// A newer card can have taken over the page. What is kept here by the card's id follows it.
    fn follows_the_page(&mut self) {
        let Some((id, round)) = self.machine.open_card() else {
            return;
        };
        if let Some(open) = &mut self.open
            && open.key.id.as_str() != id
        {
            open.key.id = id.into();
            open.round = signed(round);
        }
    }

    /// Whether a tap would be enough for something on the open card.
    pub fn could_take_a_tap(&self) -> bool {
        self.machine.could_take_a_tap()
    }

    /// For whom a signature on the open card would be.
    pub fn signs_for(&self) -> Option<SignsFor> {
        self.machine.signs_for()
    }

    /// Whether the open card still has what it was told of that.
    pub fn knows_who_signs(&self) -> bool {
        self.machine.knows_who_signs()
    }
}

fn of_approval(now: Now) -> phone_approval::Now {
    phone_approval::Now {
        steady: now.steady,
        real: now.real,
    }
}

/// The half of a tap's id that names its approval.
///
/// After a start, all that is left of an answer without an end is its line, and the line has only the id. By this half the
/// page of the card recognizes it. The other half differs for each answer.
fn mark_of(key: &ApprovalKey) -> u32 {
    let text = format!("{}\u{0}{}", key.computer, key.id);
    // A simple hash (FNV-1a), written out here because it has to be the same in every version of the app: the line may be
    // from an older one. It protects nothing.
    text.bytes().fold(0x811C_9DC5, |mark: u32, byte| {
        (mark ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    })
}

pub(super) fn mark_in(id: u64) -> u32 {
    (id >> 32) as u32
}

impl Doing {
    pub(crate) fn settings_standing_front(
        &self,
    ) -> Option<(ComputerKey, approval_standing::Front)> {
        let computer = self.approvals.machine.needs_standing()?;
        let (_, page) = self.approvals.page()?;
        Some((
            computer.into(),
            approval_standing::Front::Settings {
                card: page.id.clone(),
            },
        ))
    }

    pub(crate) fn approval_standing(
        &mut self,
        computer: &ComputerKey,
        standing: approval_standing::Standing,
        now: Now,
    ) {
        let computer = computer.as_str().to_owned();
        self.tell_approval(Event::Standing { computer, standing }, now);
    }

    pub fn changes_app_language(&mut self, language: phone_feature::causes::Language) {
        if self.language != language {
            self.language = language;
            self.approvals.has_news |= self.approvals.page.is_some();
            self.questions.has_news |= self.questions.page().is_some();
        }
    }
    /// Once for this card, and only for the lists its unnamed spending subjects need.
    pub fn asks_for_spending_names(&mut self, facts: &phone_feature::Facts) -> bool {
        let Some(open) = &self.approvals.open else {
            return false;
        };
        let Some(spends) = self
            .approvals
            .page
            .as_ref()
            .and_then(|page| page.what.as_ref()?.spending.as_ref())
        else {
            return false;
        };
        let computer = &open.key.computer;
        let Some(there) = facts
            .computer_with_key(computer)
            .filter(|it| it.session.is_some())
        else {
            return false;
        };
        let known = &mut self.approvals.spending_names;
        let ask = [
            spends.project_id.as_deref().is_some_and(|id| {
                !self.seen.approval_places.projects.contains_key(id)
                    && !facts.projects.contains_key(id)
            }),
            spends.credential_id.as_deref().is_some_and(|id| {
                !known
                    .saved
                    .get(computer)
                    .is_some_and(|names| names.contains_key(id))
            }),
        ];
        if !ask.into_iter().any(|missing| missing) {
            return false;
        }
        let tried = known.asked.entry(open.key.clone()).or_default();
        let mut reads = Vec::new();
        for (i, which) in NamesOf::ALL.into_iter().enumerate() {
            let call = which.call();
            if ask[i]
                && !tried[i]
                && there.offers.of(call.service, call.operation) == phone_feature::Offer::Yes
            {
                tried[i] = true;
                reads.push((computer.clone(), which, call));
            }
        }
        let is_reading = !reads.is_empty();
        for (computer, which, call) in reads {
            self.look_for_spending_names(computer, which, call, READING);
        }
        is_reading
    }

    /// The same for a chat that is paused at the spending limit of this sign-in, as long as nobody knows what the person calls it. Returns
    /// whether the list is read now.
    pub fn asks_for_a_sign_in(
        &mut self,
        computer: &ComputerKey,
        id: &str,
        facts: &phone_feature::Facts,
    ) -> bool {
        let its = facts.computer_with_key(computer);
        let Some((session, its)) = its.and_then(|its| Some((its.session?, its))) else {
            return false;
        };
        let call = NamesOf::Saved.call();
        let known = &mut self.approvals.spending_names;
        let is_named = (known.saved.get(computer)).is_some_and(|names| names.contains_key(id));
        if is_named || its.offers.of(call.service, call.operation) != phone_feature::Offer::Yes {
            return false;
        }
        let asked = known.asked_for_chats.entry(computer.clone());
        let (asked_in, ids) = asked.or_default();
        if *asked_in != session {
            (*asked_in, *ids) = (session, BTreeSet::new());
        }
        if !ids.insert(id.to_owned()) {
            return false;
        }
        self.look_for_spending_names(computer.clone(), NamesOf::Saved, call, READING);
        true
    }

    pub(super) fn spending_names_were_read(
        &mut self,
        computer: ComputerKey,
        pairing: Number,
        which: NamesOf,
        look: LookNumber,
        answer: Option<Answer>,
    ) {
        if self.number_of(&computer) == Some(pairing)
            && let Some(Answer::Body(body)) = answer
            && self
                .approvals
                .spending_names
                .read(computer.clone(), which, look, &body)
            && self.approvals.wanted().as_ref() == Some(&computer)
        {
            self.approvals.has_news = true;
        }
    }

    /// Labels already read from the paired vaults.
    pub fn saved_labels(&self) -> Arc<phone_feature::SavedLabels> {
        self.approvals.spending_names.saved.clone()
    }

    /// Device wording can change while a card is on screen, independently of its facts.
    pub fn changes_phone_speech(&mut self, speech: PhoneSpeech) {
        if self.approvals.speech != speech {
            self.approvals.speech = speech;
            self.approvals.has_news = true;
        }
    }

    pub(super) fn with_approval_words<R>(
        &self,
        show: impl FnOnce(&approval_words::App<'_>) -> R,
    ) -> R {
        let computer = |id: &str| {
            self.seen
                .computers
                .iter()
                .find(|it| it.key.as_str() == id)
                .map(name_of)
        };
        let fonso = |id: &str| {
            self.seen
                .fonsos
                .iter()
                .find(|it| it.agent_id == id)
                .map(|it| it.name.clone())
        };
        let computer_of_card = self.approvals.wanted();
        let project = |id: &str| {
            self.seen
                .approval_places
                .projects
                .get(id)
                .or_else(|| {
                    self.approvals
                        .spending_names
                        .project(computer_of_card.as_ref()?, id)
                })
                .map(ToString::to_string)
        };
        let saved = |id: &str| {
            let names = self
                .approvals
                .spending_names
                .saved
                .get(computer_of_card.as_ref()?)?;
            names.get(id).map(ToString::to_string)
        };
        let names_spending = self.approvals.page.as_ref().is_some_and(|page| {
            page.what
                .as_ref()
                .is_some_and(|what| what.spending.is_some())
        });
        let provider = |id: &str| {
            names_spending
                .then(|| provider_name(id, self.language))
                .flatten()
        };
        let workspace = |id: &str| {
            self.seen
                .approval_places
                .workspaces
                .get(id)
                .map(ToString::to_string)
        };
        show(&approval_words::App {
            language: self.language,
            check: check_by(self.approvals.speech),
            device: approval_words::Device::AndroidPhone,
            computer: &computer,
            fonso: &fonso,
            project: &project,
            workspace: &workspace,
            provider: &provider,
            saved: &saved,
        })
    }

    /// A signed approval can be held by its vault, which is not necessarily on the card's computer.
    pub(super) fn vault_hold_words(
        &self,
        page: &phone_approval::Page,
    ) -> Option<approval_words::standing::VaultWords> {
        use phone_approval::{NoYes, NotHere};

        let signed = page.signed.as_ref()?;
        let Some(NoYes::NotHere(NotHere::VaultWantsAWord { phone })) = &signed.no_yes else {
            return None;
        };
        let named = signed
            .vault
            .as_ref()
            .and_then(|vault| vault.name.as_deref());
        let computer = self.approvals.wanted();
        let home = self
            .seen
            .computers
            .iter()
            .find(|its| Some(&its.key) == computer.as_ref());
        let home = home.map(name_of);
        Some(approval_words::standing::vault(
            named.or(home.as_deref()).unwrap_or_default(),
            phone,
            approval_words::Device::AndroidPhone,
            self.language,
        ))
    }

    /// What the computers call this phone. `None` as long as nobody knows it.
    pub fn own_device(&self) -> Option<&str> {
        self.approvals.own_device.as_deref()
    }

    /// The phone's fingerprint is known, or it has none yet.
    ///
    /// It's sealed, so a page that was opened before the keys were doesn't know it, and is opened once more. Nothing can have been
    /// answered on it: without the keys there was no driver.
    pub fn is_called(&mut self, own_device: Option<String>, now: Now) {
        if self.approvals.own_device == own_device {
            return;
        }
        self.signs_as(own_device.clone());
        self.approvals.own_device = own_device;
        let open = self.approvals.open.as_ref();
        let open = open.map(|open| (open.key.clone(), open.opened.clone(), open.number));
        if let Some((key, opened, number)) = open {
            self.closes_approval(now);
            // Its computer is paired, or it wouldn't be open.
            let _ = self.opens_approval(key, number, now);
            if let Some(open) = &mut self.approvals.open {
                open.opened = opened;
            }
        }
    }

    // Opening and closing

    /// Opens the page. The computer of the approval has to be paired: without its name there could be no yes anyway.
    pub(super) fn opens_approval(
        &mut self,
        key: ApprovalKey,
        number: PageNumber,
        now: Now,
    ) -> Result<(), Refused> {
        if self.number_of(&key.computer).is_none() {
            return Err(Refused::NotPaired);
        }
        let names = self.names_for(&key.computer);
        self.approvals.open = Some(OpenCard {
            number,
            opened: key.clone(),
            key: key.clone(),
            round: 0,
            seen: None,
            names: names.clone(),
            is_elsewhere: false,
            computer_refuses_phone: false,
        });
        self.approvals.has_news = true;
        let opening = Opening {
            computer: key.computer.to_string(),
            id: key.id.as_str().into(),
            card: None,
            names,
            own_device: self.approvals.own_device.clone(),
        };
        self.tell_approval(Event::Open(opening), now);
        if let Some(&proof) = self.approvals.app_proofs.get(&key.computer) {
            self.tell_approval(
                Event::AppProof {
                    computer: key.computer.to_string(),
                    proof,
                },
                now,
            );
        }
        self.approvals_were_seen(now);
        Ok(())
    }

    pub(super) fn closes_approval(&mut self, now: Now) {
        if self.approvals.open.take().is_some() {
            self.tell_approval(Event::Close, now);
        }
    }

    pub(super) fn approval_app_proof(
        &mut self,
        number: Number,
        proof: phone_approval::AppProof,
        now: Now,
    ) {
        let Some(computer) = self.key_of(number) else {
            return;
        };
        let before = if proof == phone_approval::AppProof::NotKnown {
            self.approvals.app_proofs.remove(&computer)
        } else {
            self.approvals.app_proofs.insert(computer.clone(), proof)
        };
        if before.unwrap_or_default() != proof
            && self.approvals.wanted().as_ref() == Some(&computer)
        {
            self.tell_approval(
                Event::AppProof {
                    computer: computer.to_string(),
                    proof,
                },
                now,
            );
        }
    }

    pub fn session_proven(&self, computer: &ComputerKey) -> bool {
        self.approvals.app_proofs.get(computer) == Some(&phone_approval::AppProof::Proven)
    }

    pub(super) fn forget_approval_app_proof(&mut self, computer: &ComputerKey) {
        self.approvals.app_proofs.remove(computer);
    }

    // What the machine hears and says

    pub(super) fn tell_approval(&mut self, event: Event, now: Now) {
        self.tell_approval_after(event, false, now);
    }

    /// `is_verified` says that Android has just said that it's the person, by a check or by a signature, so an answer that comes of
    /// this event is behind that check.
    pub(super) fn tell_approval_after(&mut self, event: Event, is_verified: bool, now: Now) {
        let actions = self.approvals.machine.handle(event, of_approval(now));
        self.acts_on_approval(actions, is_verified, now);
    }

    pub(super) fn submit_approval(
        &mut self,
        tap: phone_approval::Tap,
        value: phone_feature::Typed,
        now: Now,
    ) {
        let mut bytes = value.take();
        let actions = self
            .approvals
            .machine
            .handle(Event::Send(tap), of_approval(now));
        let mut actions = actions.into_iter();
        match actions.next() {
            Some(Action::Seal(what)) => {
                let value = phone_sealed::Typed::new(std::mem::take(&mut *bytes));
                let random = phone_feature::Random::system().bytes();
                let sealed = phone_sealed::Submission::new(value, random).seal(&what);
                self.acts_on_approval(actions, false, now);
                self.tell_approval(
                    Event::Sealed {
                        version: what.version,
                        sealed,
                    },
                    now,
                );
            }
            first => self.acts_on_approval(first.into_iter().chain(actions), false, now),
        }
    }

    fn acts_on_approval(
        &mut self,
        actions: impl IntoIterator<Item = Action>,
        is_verified: bool,
        now: Now,
    ) {
        self.approvals.follows_the_page();
        for action in actions {
            match action {
                Action::Seal(_) => (),
                Action::Read(id, call) => {
                    let computer = ComputerKey::from(call.computer.as_str());
                    self.look_for_an_approval(id, computer, call_of(call), READING, now);
                }
                Action::OpenText(id, call) => {
                    let computer = ComputerKey::from(call.computer.as_str());
                    self.look_for_a_text(id, computer, call_of(call), READING);
                }
                Action::ShowText(text) => {
                    self.approvals.text = Some(Arc::new(*text));
                    self.approvals.text_is_new = true;
                }
                Action::Check(check) => {
                    self.approvals.check = Some(check.number);
                    let words = self.with_approval_words(|app| {
                        let about = self.approvals.reading();
                        approval_words::check(&check, about.as_ref(), app)
                    });
                    self.act(Do::Ask(Ask::Check {
                        check: Box::new(check),
                        words: Box::new(words),
                    }));
                }
                Action::EndCheck(number) => {
                    if self.approvals.check.take_if(|it| *it == number).is_some() {
                        self.act(Do::TakeBack);
                    }
                }
                Action::Answer {
                    number,
                    call,
                    until,
                    sealed,
                    sealed_after_check,
                } => self.answers(
                    number,
                    call,
                    until,
                    is_verified || sealed_after_check,
                    sealed,
                    now,
                ),
                Action::Sign(sign) => self.asks_for_the_yes(*sign, now),
                Action::EndSign(number) => self.needs_no_signature(SignFor::Card(number)),
                Action::SignByTap(sign) => self.signs_by_tap(*sign),
                Action::Introduce(its) => self.introduces_the_second_key(*its),
                Action::ToTheVault(yes) => self.yes_goes_to_the_vault(*yes, now),
                Action::Note(note) => (self.record)(Note::Signing(SigningNote::Page(note))),
            }
        }
        let page = self.approvals.machine.page();
        if page != self.approvals.page {
            self.approvals.page = page;
            self.approvals.has_news = true;
        }
        self.goes_to_its_own_page();
        self.approvals.drops_an_old_text();
        self.notes_what_is_unknown();
        self.has_a_last_word(now);
    }

    /// Whichever way has led to the card, it's the feature's page that shows it.
    fn goes_to_its_own_page(&mut self) {
        let page = self.approvals.page.as_ref();
        let page = page.filter(|page| page.state == phone_approval::State::HasItsOwnPage);
        let what = page.and_then(|page| page.what.as_ref());
        if let Some(kind) = what.and_then(|what| what.kind.own_page())
            && let Some(open) = &mut self.approvals.open
            && !std::mem::replace(&mut open.is_elsewhere, true)
        {
            let card = open.key.clone();
            self.act(Do::HasItsOwnPage(kind, card));
        }
    }

    fn answers(
        &mut self,
        number: AnswerId,
        call: phone_approval::Call,
        until: Millis,
        is_verified: bool,
        is_sealed: bool,
        now: Now,
    ) {
        let Some(open) = &mut self.approvals.open else {
            return;
        };
        open.computer_refuses_phone = false;
        let (key, round) = (open.key.clone(), open.round);
        self.approvals.answers.push(SentAnswer {
            number,
            key: key.clone(),
            is_behind_a_check: is_verified,
            is_sealed,
            news: Vec::new(),
        });
        let params = RawValue::from_string(call.params).ok().map(Json::from);
        let computer = self.number_of(&key.computer);
        let Some((params, computer)) = params.zip(computer) else {
            return self.approval_ended(number, Answered::NotSent, now);
        };
        let mark = u64::from(mark_of(&key)) << 32;
        let tap = PageTap {
            id: mark | (self.ids.next() & u64::from(u32::MAX)),
            owner: Owner::Approval(number),
            computer,
            fonso: None,
            tap: Tap::Approve(Approve { params }),
            at: None,
            until: Some(until),
            settles: Some((NeedsKey::Approval(key), round)),
        };
        self.page_taps(tap, now);
    }

    // The check of the person

    /// Android has answered, at the moment `at`. An answer to a check that isn't open any more changes nothing.
    pub fn checked(&mut self, checked: Checked, at: Millis, now: Now) {
        if let Some(number) = self.approvals.check.take() {
            let is_verified = checked == Checked::Verified;
            self.tell_approval_after(Event::Checked(number, checked, at), is_verified, now);
        }
    }

    /// Whether Android checks the person just now. Its page may take the app out of the front.
    pub fn is_checking(&self) -> bool {
        self.approvals.is_checking() || self.signing.is_asking()
    }

    /// The phone was locked. What was allowed behind a check and hasn't left yet doesn't leave any more: whoever unlocks
    /// the phone may be somebody else, and doesn't have the card in front of them.
    ///
    /// An answer that was already handed to the client library, which sends it to the computer, isn't withdrawn, also if it still
    /// waits for its turn there. The person gave that yes with their own finger before the phone was locked, so it may leave.
    pub fn was_locked(&mut self, now: Now) {
        self.signs_nothing_when_locked(now);
        let checked = self.approvals.answers.iter();
        let checked: Vec<AnswerId> = checked
            .filter(|answer| answer.is_behind_a_check)
            .map(|answer| answer.number)
            .collect();
        for number in self.voids(&checked) {
            self.approval_ended(number, Answered::NotSent, now);
        }
        self.tell_changes(phone_changes::Event::Locked, None, now);
    }

    // The ends

    pub(super) fn approval_was_answered(
        &mut self,
        number: AnswerId,
        end: phone_changes::End,
        answer: Option<&Answer>,
        sent_at: Millis,
        now: Now,
    ) {
        if matches!(&end, phone_changes::End::Refused(refused) if refused.why == phone_changes::Why::NotPaired)
            && let Some(open) = &mut self.approvals.open
            && self
                .approvals
                .answers
                .iter()
                .any(|answer| answer.number == number && answer.key == open.key)
        {
            open.computer_refuses_phone = true;
            self.approvals.has_news = true;
        }
        let end = end_for_an_approval(end, answer, sent_at);
        self.approval_ended(number, end, now);
    }

    pub(super) fn approval_phone_was_accepted(&mut self, computer: &ComputerKey) {
        if let Some(open) = &mut self.approvals.open
            && open.key.computer == *computer
            && std::mem::take(&mut open.computer_refuses_phone)
        {
            self.approvals.has_news = true;
        }
    }

    /// Tells the machine the one end of an answer, and then what has waited for it.
    fn approval_ended(&mut self, number: AnswerId, end: Answered, now: Now) {
        let mut answers = self.approvals.answers.iter();
        let Some(place) = answers.position(|answer| answer.number == number) else {
            return;
        };
        let answer = self.approvals.answers.remove(place);
        if answer.is_sealed && matches!(end, Answered::NotKnown(None)) {
            // An ending notice that arrived during the send must veto a repeat. On a confirmed answer, the
            // reply still comes first so the page can say who allowed it.
            for came in answer.news {
                self.tell_approval(Event::Came(came), now);
            }
            return self.tell_approval(Event::Answered(number, end), now);
        }
        self.tell_approval(Event::Answered(number, end), now);
        for came in answer.news {
            self.tell_approval(Event::Came(came), now);
        }
    }

    pub(super) fn answer_can_leave(&mut self, number: AnswerId, now: Now) -> bool {
        let Some(answer) = self
            .approvals
            .answers
            .iter_mut()
            .find(|answer| answer.number == number)
        else {
            return false;
        };
        // The computer can report that an approval ended while its answer is still queued. Apply that news before sending.
        for came in std::mem::take(&mut answer.news) {
            self.tell_approval(Event::Came(came), now);
        }
        self.approvals.machine.may_leave(number)
    }

    pub(super) fn approval_was_read(
        &mut self,
        id: phone_approval::ReadId,
        asked: Millis,
        answer: Option<Answer>,
        now: Now,
    ) {
        let reading = match answer {
            Some(Answer::Body(body)) => {
                let card: Option<Value> = serde_json::from_slice(&body).ok();
                if let Some(card) = card {
                    self.notes_the_round(card.get("result").unwrap_or(&card));
                }
                Reading::Answered(body, age(asked))
            }
            Some(Answer::Refused { code, .. }) => Reading::Refused(code, age(asked)),
            None => Reading::Failed,
        };
        self.tell_approval(Event::Read(id, reading), now);
    }

    /// A text was opened, or not. Nothing of the answer is noted anywhere.
    pub(super) fn text_was_opened(&mut self, id: TextId, answer: Option<Answer>, now: Now) {
        let end = match answer {
            Some(Answer::Body(body)) => TextEnd::Answered(body),
            Some(Answer::Refused { code, .. }) => TextEnd::Refused(code),
            None => TextEnd::Failed,
        };
        self.tell_approval(Event::TextCame(id, end), now);
    }

    /// The app is in front, or not any more. Nobody else may find a text that has to be read on the screen, or in the memory.
    pub(super) fn text_hears_of_the_front(&mut self, is_in_front: bool, now: Now) {
        self.tell_approval(Event::InFront(is_in_front), now);
    }

    /// The session with a computer is over.
    pub(super) fn text_hears_of_the_end(&mut self, computer: &ComputerKey, now: Now) {
        if self.approvals.wanted().as_ref() == Some(computer) {
            self.tell_approval(Event::ConnectionEnded, now);
        }
    }

    // The lists

    /// The watch has said something about this card. It's the only one that says later what became of a thing that was
    /// allowed, so also a card that has ended is passed on.
    ///
    /// **While the same card is being answered from here, that it has ended waits.** See
    /// [`questions_were_seen`](Self::questions_were_seen).
    pub(super) fn card_came(&mut self, computer: &ComputerKey, card: Json, now: Now) {
        let value: Value = serde_json::from_str(card.get()).unwrap_or_default();
        let came = phone_approval::Came {
            computer: computer.to_string(),
            card,
            age: age(now.steady),
        };
        let id = value.get("elicitationId").and_then(Value::as_str);
        let is_pending = value.get("state").and_then(Value::as_str) == Some("pending");
        let mut answers = self.approvals.answers.iter_mut();
        let answer = answers
            .find(|answer| answer.key.computer == *computer && Some(answer.key.id.as_str()) == id);
        if let Some(answer) = answer.filter(|_| !is_pending) {
            return answer.news.push(came);
        }
        self.notes_the_round(&value);
        self.tell_approval(Event::Came(came), now);
    }

    /// Tells the page the whole list of its computer when it has changed, and the names.
    pub(super) fn approvals_were_seen(&mut self, now: Now) {
        let Some(computer) = self.approvals.wanted() else {
            return;
        };
        // It's beside the page and not in it, because what the page says hasn't changed with it.
        let face = self.seen.face.clone().unwrap_or_default();
        if self.approvals.face != face {
            self.approvals.face = face;
            self.approvals.has_news = true;
        }
        let seen = (self.seen.approvals.clone()).filter(|seen| seen.computer == computer);
        // A card whose yes may have counted before the start mustn't offer a no. So none is shown before that is known.
        let seen = seen.filter(|_| self.vaults.are_known());
        let names = self.names_for(&computer);
        let Some(open) = &mut self.approvals.open else {
            return;
        };
        if names != open.names {
            open.names = names.clone();
            self.tell_approval(Event::Names(names), now);
        }
        let Some(open) = &mut self.approvals.open else {
            return;
        };
        let is_new = |last: &SeenApprovals, seen: &SeenApprovals| {
            last.cards != seen.cards || last.asked != seen.asked
        };
        let Some(seen) = seen else {
            return;
        };
        if (open.seen.as_ref()).is_some_and(|last| !is_new(last, &seen)) {
            return;
        }
        open.seen = Some(seen.clone());
        for card in &seen.cards {
            if let Ok(card) = serde_json::from_str(card.get()) {
                self.notes_the_round(&card);
            }
        }
        let listed = Listed {
            computer: computer.to_string(),
            cards: seen.cards,
            age: age(seen.asked),
        };
        self.tell_approval(Event::Listed(listed), now);
    }

    fn names_for(&self, computer: &ComputerKey) -> Names {
        let it = (self.seen.computers.iter()).find(|its| its.key == *computer);
        let mut names = Names {
            computer: it.map(name_of).unwrap_or_default(),
            ..Names::default()
        };
        self.names_what_is_signed(computer, &mut names);
        names
    }

    /// Remembers which filing of the open card is there, because that is what an answer settles.
    fn notes_the_round(&mut self, card: &Value) {
        if let Some(open) = &mut self.approvals.open
            && card.get("elicitationId").and_then(Value::as_str) == Some(open.key.id.as_str())
        {
            let round = card.get("round").and_then(Value::as_u64);
            open.round = signed(round.unwrap_or_default()).max(open.round);
        }
    }

    /// A card is read again that couldn't be read, or that says what its computer can do.
    pub(super) fn looks_at_the_card_again(&mut self, now: Now) {
        self.tell_approval(Event::LookAgain, now);
    }

    fn notes_what_is_unknown(&mut self) {
        let unknown = self.approvals.machine.unknown();
        if unknown != self.approvals.unknown {
            self.approvals.unknown = unknown.to_vec();
            if !self.approvals.unknown.is_empty() {
                (self.record)(Note::UnknownInCard(self.approvals.unknown.clone()));
            }
        }
    }

    /// The last core has sent an answer and never heard its end. Once the card says that it was answered from this phone,
    /// nobody has to be told any more that it may have been.
    fn has_a_last_word(&mut self, now: Now) {
        let is_ours = matches!(
            self.approvals.page.as_ref().map(|page| &page.state),
            Some(State::Settled(settled)) if settled.by == By::ThisPhone
        );
        if is_ours && let Some(open) = &self.approvals.open {
            let (mark, computer) = (mark_of(&open.key), open.key.computer.clone());
            self.told_by_the_card(mark, &computer, now);
        }
        self.app.waits_for_a_card = self.approvals.open.as_ref().and_then(|open| {
            let page = self.approvals.page.as_ref()?;
            // Until the card has been read, its page can't have a word.
            (page.state == State::Looking).then(|| mark_of(&open.key))
        });
        self.app.has_news = true;
    }
}

/// What this phone calls a computer.
pub(super) fn name_of(its: &SeenComputer) -> String {
    match &its.name.mark {
        // Two computers with one name have to be told apart, here more than anywhere.
        Some(mark) => format!("{} ({mark})", its.name.name),
        None => its.name.name.to_string(),
    }
}

/// How the words on a button speak of Android's check of the person. Once Android has said which check it uses, the app draws its sign on the
/// button, and the words say only what the button does. Until then there's no sign, so the words have to say that a check comes.
pub(crate) fn check_by(speech: PhoneSpeech) -> approval_words::CheckBy {
    match speech.check {
        Some(_) => approval_words::CheckBy::Icon,
        None => approval_words::CheckBy::ThenVerify,
    }
}

fn provider_name(id: &str, language: phone_feature::causes::Language) -> Option<String> {
    use phone_feature::causes::{Of, known_name};
    known_name(Of::Provider, id, language)
}

fn call_of(call: phone_approval::Call) -> Call {
    Call {
        service: call.service,
        operation: call.operation,
        params: call.params,
    }
}
