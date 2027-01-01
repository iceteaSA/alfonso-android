//! What may be done without asking: the lists of all computers while their page is shown, the page itself, and what the person ends
//! there.
//!
//! `phone_permissions` decides what stands on the page, when it can be ended, and what an answer means. It numbers each reading that
//! it wants, and hears of each once. The keeper decides when something is read, and knows nothing of these numbers. They are brought
//! together here:
//!
//! | From | To | Rule | In |
//! |---|---|---|---|
//! | the page opens, the app comes to the front with it | keeper `MustRead`, `Wanted` | first what is on the storage, because a computer needn't send again what stands there | [`begin_the_permissions`](Meeting::begin_the_permissions) |
//! | the rules: this list is needed, after a tap or the end of a revoke | keeper `MustRead` | it waits for the next reading, and after the page was left for the next opening | [`waits_for_a_list`](Meeting::waits_for_a_list) |
//! | keeper `Read` | rules, driver | the call is that of the newest one that waits, or of a new one | [`read_permissions`](Meeting::read_permissions) |
//! | driver: an answer, a refusal | rules, then keeper | all that the reading was for have come back with it | [`permissions_answered`](Meeting::permissions_answered) |
//! | driver, keeper: a reading was given up, or its session is over | | what it was for waits again | [`permissions_brought_nothing`](Meeting::permissions_brought_nothing) |
//! | driver: it has failed or was too slow | rules `NoAnswer` | the same, unless it has waited for half a minute | [`permissions_were_waited_for`](Meeting::permissions_were_waited_for) |
//! | rules: a computer that has just started is due once more | keeper `MustRead` | only while the page of the permissions itself is in front | [`permissions_tick`](Meeting::permissions_tick) |
//! | half a minute | rules `NoAnswer` | only while no list of this computer is on its way | [`permissions_tick`](Meeting::permissions_tick) |
//! | the person has said yes | [`Doing`](crate::doing::Doing), as a [`Fact`] | each call once | [`on_permissions`](Meeting::on_permissions) |
//! | the end of such a call | rules | | [`revoke_ended`](Meeting::revoke_ended) |
//! | the rules: a computer has to prepare what is signed | [`Doing`](crate::doing::Doing), as a [`Fact`] | after whatever has led to it | [`permissions_want_something`](Meeting::permissions_want_something) |
//! | the end of a preparation | rules | | [`permissions_were_prepared`](Meeting::permissions_were_prepared) |
//! | something is to be signed, or nothing any more | [`Doing`](crate::doing::Doing), as a [`Fact`] | it says whether this phone may | [`permissions_have_a_signer`](Meeting::permissions_have_a_signer) |
//! | the person has said yes to it | [`Doing`](crate::doing::Doing), as a [`Fact`] | Android asks who they are | [`on_permissions`](Meeting::on_permissions) |
//! | the signature | rules, then [`Doing`](crate::doing::Doing) with what goes to the computer | not when the sheet has changed meanwhile | [`permissions_were_signed`](Meeting::permissions_were_signed) |
//! | how far that is | rules | also when the page was left, and after a start | [`permissions_were_published`](Meeting::permissions_were_published) |
//! | rules: the list has changed | the storage | at most once in ten seconds | [`keep_the_lists`](Meeting::keep_the_lists) |
//!
//! **A page of a feature can show how far the rules of one computer are,** beside the page of the permissions or without it. For that the
//! list of that computer is read and kept as for the page itself, and the rules are closed only when neither is there any more. What is
//! asked belongs to the page of the permissions alone, and goes with it. See [`rules_are_for_a_feature`](Meeting::rules_are_for_a_feature).
//!
//! **Once the page is left, nothing is read any more.** A list that the rules still want then, because a revoke has ended meanwhile, is
//! read when the page opens again. To say instead that nothing has come would show the computer as silent.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use phone_approval::NotHere;
use phone_changes::{Answer, RecordsState};
use phone_feature::{Facts, Removable, ServiceRules};
use phone_link::{ComputerId, Event, Rank, ReadingId, Refusal, Thing, Wanted};
use phone_permissions::{
    Ask, Asking, CallId, Came, Choice, Computer, End, Fonso, Permissions, PrepareId, Published,
    QuestionId, SeenWentBack, SignEnd, SigningId, Taken, Why, phone_signed,
};
use phone_views::{ComputerKey, Millis, Now};
use serde::Deserialize;

use super::{Meeting, Place, Reading, endings, reasons, wording};
use crate::calls;
use crate::doing::{Fact, PermissionsSigner, RevokeEnd};
use crate::driver::Order;
use crate::kotlin::{Batch, Content, Note, View};
use crate::pages::PageNumber;
use crate::permissions::{
    OnPermissions, PermissionsFacts, PermissionsForm, PermissionsFound, PermissionsNote,
    PermissionsShown,
};
use crate::storing::Job;

/// For so long a list is waited for that isn't on its way, like the end of every tap.
const WAITS: Millis = 30_000;

/// What is kept on the storage is written at most this often.
const BETWEEN_WRITES: Millis = 10_000;

/// How far the lists on the storage are.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kept {
    /// Nobody has opened the page yet.
    NotRead,
    Asked,
    Read,
}

/// The page, while it's open.
struct Open {
    number: PageNumber,
    form: PermissionsForm,
}

/// A list that the rules want, until they hear of it.
struct Waiting {
    ask: Ask,
    /// Then they hear that nothing has come.
    until: Millis,
}

/// What is remembered of each computer.
#[derive(Default)]
pub(super) struct Lists {
    /// The oldest first.
    waiting: Vec<Waiting>,
    /// The rules know that it doesn't answer, and nothing has changed since.
    is_silent: bool,
    /// The code with which it has last refused its list.
    refused: Option<String>,
}

/// What is remembered here between two calls.
pub(super) struct Allowed {
    rules: Permissions,
    kept: Kept,
    open: Option<Open>,
    /// The computer whose rules a page of a feature shows.
    rules_of: Option<ComputerKey>,
    /// What can be removed of these rules may be something else than the feature has heard.
    rules_are_old: bool,
    /// What each reading that is under way is for.
    readings: HashMap<ReadingId, Vec<Waiting>>,
    /// The Fonsos or the computers may be called otherwise than the rules have heard.
    names_are_old: bool,
    computers: Vec<Computer>,
    can_dismiss_went_back: Vec<ComputerKey>,
    fonsos: Vec<Fonso>,
    /// The page may be another one than the last that was made.
    is_old: bool,
    /// The last one that was made.
    made: Option<PermissionsFacts>,
    revision: u64,
    /// The computer that has prepared what is to be signed, as it was told last.
    signs_at: Option<ComputerKey>,
    /// Whether this phone may sign it.
    signer: Option<PermissionsSigner>,
    /// The signature that Android was asked for last.
    signing: Option<SigningId>,
    /// When its rows are others although nothing has happened, on the clock that only runs forward.
    changes_at: Option<Millis>,
    /// The lists that have changed since they were written.
    unwritten: BTreeSet<ComputerKey>,
    may_write_at: Millis,
    jobs: Vec<Job>,
}

impl Allowed {
    pub fn new() -> Self {
        Self {
            rules: Permissions::new(),
            kept: Kept::NotRead,
            open: None,
            rules_of: None,
            rules_are_old: false,
            readings: HashMap::new(),
            names_are_old: true,
            computers: Vec::new(),
            can_dismiss_went_back: Vec::new(),
            fonsos: Vec::new(),
            is_old: false,
            made: None,
            revision: 0,
            signs_at: None,
            signer: None,
            signing: None,
            changes_at: None,
            unwritten: BTreeSet::new(),
            may_write_at: Millis::MIN,
            jobs: Vec::new(),
        }
    }

    /// Whether a list of this computer is on its way.
    fn reads_from(&self, computer: &ComputerKey) -> bool {
        let mut under_way = self.readings.values().flatten();
        under_way.any(|one| one.ask.computer == *computer)
    }

    /// Whether a page is open that shows something of the permissions.
    pub fn are_looked_at(&self) -> bool {
        self.open.is_some() || self.rules_of.is_some()
    }

    /// Whether what this computer says stands on such a page.
    fn shows(&self, computer: &ComputerKey) -> bool {
        self.open.is_some() || self.rules_of.as_ref() == Some(computer)
    }

    /// Something has happened that can stand on these pages.
    fn may_differ(&mut self) {
        self.is_old = true;
        self.rules_are_old = true;
    }

    /// The page of the permissions is another one now, or gone. What was asked goes with it, and how far the rules are only when nobody
    /// shows that any more.
    fn ends_the_page(&mut self) {
        match self.rules_of {
            Some(_) => self.rules.close_over_the_rules(),
            None => self.rules.close(),
        }
    }

    /// The pages have heard something, and it may have been a name or a place.
    pub fn names_may_differ(&mut self) {
        self.names_are_old = true;
    }
}

fn removable(its: phone_permissions::Removable) -> Removable {
    use phone_permissions::Removable as Its;
    match its {
        Its::NotOffered => Removable::NotOffered,
        Its::Offered { asks_the_person } => Removable::Offered { asks_the_person },
        Its::Underway => Removable::Underway,
        Its::Pending => Removable::Pending,
        Its::Removed => Removable::Removed,
    }
}

/// Only a word that surely isn't a private text goes to the record.
fn is_a_code(code: &str) -> bool {
    let is_plain = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_';
    (1..=64).contains(&code.len()) && code.bytes().all(is_plain)
}

/// The code with which a computer has refused to revoke something. It stands in the answer or, when several things could have been
/// named, in the entry of the only one.
fn code_in(answer: &[u8]) -> Option<String> {
    #[derive(Deserialize)]
    struct One {
        outcome: Option<String>,
        code: Option<String>,
        #[serde(default)]
        results: Vec<One>,
    }
    #[derive(Deserialize)]
    struct Envelope {
        result: One,
    }
    #[derive(Deserialize)]
    struct Failed {
        error: Failure,
    }
    #[derive(Deserialize)]
    struct Failure {
        code: String,
    }
    // A module that refuses a call says so in its answer.
    if let Ok(failed) = serde_json::from_slice::<Failed>(answer) {
        return Some(failed.error.code);
    }
    let bare = || serde_json::from_slice::<One>(answer).ok();
    let one = serde_json::from_slice::<Envelope>(answer).map(|it| it.result);
    let mut one = one.ok().or_else(bare)?;
    if let Some(first) = one.results.pop() {
        one = first;
    }
    one.code
        .filter(|_| one.outcome.as_deref() == Some("refused"))
}

impl Meeting {
    // Opening and leaving

    /// The person looks at the page now, in this form.
    pub fn opens_permissions(&mut self, form: PermissionsForm, number: PageNumber, now: Now) {
        self.allowed.ends_the_page();
        let asks = self.asks_in(&form);
        self.allowed.open = Some(Open { number, form });
        self.permissions_start_over();
        for ask in asks {
            // The page reads every list anyway, and one reading is enough for both.
            self.waits_quietly(ask, now);
        }
        self.permissions_begin(now);
    }

    /// The question that this form is about. The others have none until the person taps on a row.
    fn asks_in(&mut self, form: &PermissionsForm) -> Vec<Ask> {
        let PermissionsForm::Removal {
            computer,
            module,
            id,
        } = form
        else {
            return Vec::new();
        };
        self.permissions_hear_the_names();
        self.allowed.rules.press_id(computer, module, id)
    }

    /// Reads what somebody has begun to look at, after what is on the storage.
    fn permissions_begin(&mut self, now: Now) {
        match self.allowed.kept {
            Kept::NotRead => {
                self.allowed.kept = Kept::Asked;
                self.allowed.jobs.push(Job::ReadPermissions);
            }
            Kept::Asked => {}
            Kept::Read => self.begin_the_permissions(now),
        }
    }

    /// The person looks at another page. A revoke that is under way goes on.
    pub(super) fn leave_the_permissions(&mut self) {
        if self.allowed.open.take().is_some() {
            self.allowed.ends_the_page();
            self.allowed.made = None;
            self.allowed.changes_at = None;
        }
    }

    /// A page of a feature shows how far the rules of this computer are, or none does any more. Returns whether that's news.
    pub fn rules_are_for_a_feature(&mut self, computer: Option<&ComputerKey>, now: Now) -> bool {
        if self.allowed.rules_of.as_ref() == computer {
            return false;
        }
        self.allowed.rules_of = computer.cloned();
        self.allowed.rules_are_old = true;
        if self.allowed.open.is_some() {
            // Everything is read for that page anyway.
            return true;
        }
        if computer.is_some() {
            self.permissions_begin(now);
        } else {
            self.allowed.rules.close();
        }
        self.want();
        self.settle(now);
        true
    }

    /// How far these rules are. It's the same piece again if nothing has changed.
    pub fn rules_for_a_feature(
        &mut self,
        known: Option<&Arc<ServiceRules>>,
    ) -> Option<Arc<ServiceRules>> {
        let allowed = &mut self.allowed;
        let computer = allowed.rules_of.as_ref()?;
        let known = known.filter(|known| known.computer == *computer);
        if !std::mem::take(&mut allowed.rules_are_old)
            && let Some(known) = known
        {
            return Some(known.clone());
        }
        let rules = allowed.rules.service_rules(computer).into_iter();
        let rules = ServiceRules {
            computer: computer.clone(),
            rules: rules.map(|(id, its)| (id, removable(its))).collect(),
        };
        let same = known.filter(|known| ***known == rules);
        Some(same.cloned().unwrap_or_else(|| Arc::new(rules)))
    }

    /// The storage says what computers had last said.
    pub fn permissions_were_read(&mut self, kept: Vec<(ComputerKey, Vec<u8>)>, now: Now) {
        self.allowed.kept = Kept::Read;
        self.permissions_hear_the_names();
        for (computer, list) in kept {
            // Without one that can be read, the computer is asked for the whole list.
            let _ = self.allowed.rules.restore(&computer, &list);
        }
        self.allowed.may_differ();
        self.begin_the_permissions(now);
    }

    /// Whether lists are to be up to date: somebody looks at them, and the rules know what was kept.
    fn permissions_are_read(&self) -> bool {
        let is_front = matches!(self.place, Place::Front(_));
        self.allowed.are_looked_at() && self.allowed.kept == Kept::Read && is_front
    }

    /// Whether that's so for the list of this computer.
    fn is_read_for_them(&self, computer: &ComputerKey) -> bool {
        self.permissions_are_read() && self.allowed.shows(computer)
    }

    /// Reads the list of each computer that is shown now: a page was opened, or the app has come to the front with it.
    pub(super) fn begin_the_permissions(&mut self, now: Now) {
        if !self.permissions_are_read() {
            return;
        }
        self.permissions_hear_the_names();
        let allowed = &self.allowed;
        for computer in (self.computers.iter_mut()).filter(|its| allowed.shows(&its.key)) {
            // What has waited since the page was left waits for the computer from now on.
            for waiting in &mut computer.lists.waiting {
                waiting.until = now.steady.saturating_add(WAITS);
            }
            computer.lists.is_silent = false;
            // Before the keeper hears that it's shown. Otherwise it would begin one reading for each of the two.
            let event = Event::MustRead(computer.id, Thing::Permissions);
            self.events.push_back(event);
        }
        self.want();
        self.wait_for_the_silent(now);
        self.settle(now);
    }

    /// The lists for the page that is shown.
    pub(super) fn wanted_permissions(&self) -> Vec<Wanted> {
        if !self.permissions_are_read() {
            return Vec::new();
        }
        let computers = (self.computers.iter()).filter(|its| self.allowed.shows(&its.key));
        let wanted = computers.map(|its| Wanted {
            computer: its.id,
            thing: Thing::Permissions,
            rank: Rank::OnScreen,
        });
        wanted.collect()
    }

    /// The paired computers are others. What an unpaired one has said goes at once, also while nobody looks: when the same computer
    /// is paired again, it begins with nothing.
    pub(super) fn permissions_know_the_paired(&mut self, now: Now) {
        if self.allowed.kept == Kept::Read {
            self.allowed.names_are_old = true;
            self.permissions_hear_the_names();
            self.wait_for_the_silent(now);
        }
    }

    // What the person does

    /// An input for another opening than the present one was made on what the screen still showed, and does nothing.
    pub fn on_permissions(&mut self, page: PageNumber, input: OnPermissions, now: Now) {
        let open = self.allowed.open.as_ref();
        if open.is_none_or(|open| open.number != page) {
            return;
        }
        let is_first = matches!(open.map(|open| &open.form), Some(PermissionsForm::Holders));
        self.allowed.may_differ();
        match input {
            OnPermissions::Look(form) => {
                let asks = self.asks_in(&form);
                if let Some(open) = &mut self.allowed.open {
                    open.form = form;
                }
                self.wait_for_lists(asks, now);
            }
            OnPermissions::Press(row) => self.presses(|rules| rules.press(&row), now),
            OnPermissions::PressConfirm(row, computer) => {
                self.presses(|rules| rules.press_confirm(&row, &computer), now);
            }
            OnPermissions::PressConfirmAll(holder, computer) => {
                self.presses(|rules| rules.press_confirm_all(&holder, &computer), now);
            }
            OnPermissions::Again => self.presses(Permissions::again, now),
            OnPermissions::Confirm(question, on) => {
                let choice = match on {
                    None => match self.allowed.rules.asking() {
                        Some(phone_permissions::Asking::Ask(asked)) => asked.on_several().cloned(),
                        _ => None,
                    },
                    Some(computer) => self.name_of(&computer).map(Choice::Only),
                };
                let calls = choice.map(|choice| self.allowed.rules.confirm(question, &choice));
                let calls = calls.into_iter().flatten().map(Fact::Revoke);
                self.facts.extend(calls);
            }
            OnPermissions::Sign(question) => self.signs_permissions(question, now),
            OnPermissions::Dismiss => self.allowed.rules.dismiss(),
            OnPermissions::PutAway(said) => self.allowed.rules.put_away(said),
            OnPermissions::DismissWentBack(computer, noticed_at_ms) => {
                if is_first
                    && let Some(seen) = self
                        .allowed
                        .rules
                        .dismiss_went_back(&computer, noticed_at_ms)
                {
                    self.facts.push(Fact::SeenWentBack(seen));
                }
            }
        }
    }

    /// The name of a computer as it stands in the open question. An answer has to name exactly what was offered.
    fn name_of(&self, computer: &ComputerKey) -> Option<Arc<phone_permissions::ComputerName>> {
        let Some(Asking::Ask(question)) = self.allowed.rules.asking() else {
            return None;
        };
        let offered = question.choices.iter().find_map(|choice| match choice {
            Choice::Only(name) if name.key == *computer => Some(name),
            _ => None,
        });
        offered.cloned()
    }

    fn presses(&mut self, press: impl FnOnce(&mut Permissions) -> Vec<Ask>, now: Now) {
        self.permissions_hear_the_names();
        let asks = press(&mut self.allowed.rules);
        self.wait_for_lists(asks, now);
    }

    fn wait_for_lists(&mut self, asks: Vec<Ask>, now: Now) {
        for ask in asks {
            self.waits_for_a_list(ask, now);
        }
        self.settle(now);
    }

    /// The last list, or something else, can have been what the rules had waited for, or can have ended what was asked.
    pub(super) fn permissions_want_something(&mut self) {
        let allowed = &mut self.allowed;
        let prepare = allowed.rules.to_prepare();
        self.facts.extend(prepare.map(Fact::Prepare));
        let signing = allowed.rules.signing();
        if let Some(old) = allowed.signing.take_if(|old| signing != Some(*old)) {
            self.facts.push(Fact::SignsNoMore(old));
        }
        let signs_at = match allowed.rules.asking() {
            Some(Asking::Sign(sheet)) => Some(&sheet.computer.key),
            _ => None,
        };
        if signs_at != allowed.signs_at.as_ref() {
            allowed.signs_at = signs_at.cloned();
            // What was said about another computer doesn't count for this one.
            allowed.signer = None;
            self.facts.push(Fact::SignsAt(allowed.signs_at.clone()));
        }
    }

    /// Whether this phone may sign what the page shows.
    pub fn permissions_have_a_signer(&mut self, signer: Option<PermissionsSigner>) {
        self.allowed.signer = signer;
        self.allowed.may_differ();
    }

    fn signs_permissions(&mut self, question: QuestionId, now: Now) {
        let Some(PermissionsSigner {
            key: Ok(key),
            clock,
        }) = &self.allowed.signer
        else {
            return;
        };
        let time = match clock {
            Some(ahead) => phone_signed::Now {
                ms: now.steady.saturating_add(*ahead),
                by: phone_signed::Clock::Computer,
            },
            None => phone_signed::Now {
                ms: now.real,
                by: phone_signed::Clock::Phone,
            },
        };
        if let Some(sign) = self.allowed.rules.sign(question, key, time) {
            self.allowed.signing = Some(sign.id);
            self.facts.push(Fact::Sign(sign));
        }
    }

    /// Android's prompt has ended.
    pub fn permissions_were_signed(&mut self, id: SigningId, end: &phone_approval::SignEnd) {
        use phone_approval::SignEnd as Ends;
        let end = match end {
            Ends::Signature(signature) => SignEnd::Signature(signature),
            Ends::Cancelled => SignEnd::NotVerified,
            Ends::KeyGone | Ends::NotPossible(_) => SignEnd::NotPossible,
        };
        let publish = self.allowed.rules.signed(id, end);
        self.facts.extend(publish.map(Fact::Publish));
        self.allowed.may_differ();
    }

    /// How far signed records are, also when the page was left meanwhile, and those from before the start.
    pub fn permissions_were_published(
        &mut self,
        computer: &ComputerKey,
        about: &str,
        state: &RecordsState,
        now: Now,
    ) {
        self.permissions_hear_the_names();
        let state = match state {
            RecordsState::UnderWay => Published::UnderWay,
            RecordsState::Unsure => Published::Unsure,
            RecordsState::Taken => Published::Taken,
            RecordsState::Refused(code) => {
                if is_a_code(code) {
                    self.note_permissions(computer, PermissionsNote::NotPublished(code.clone()));
                }
                Published::Refused(code)
            }
            RecordsState::NotSent => Published::NotSent,
            RecordsState::MaybeSent => Published::MaybeSent,
        };
        if let Some(ask) = self.allowed.rules.published(computer, about, state) {
            self.waits_for_a_list(ask, now);
        }
        self.allowed.may_differ();
        self.settle(now);
    }

    /// A computer has prepared what the person signs, or has said why not, or nothing.
    pub fn permissions_were_prepared(
        &mut self,
        id: PrepareId,
        computer: &ComputerKey,
        answer: Option<&Answer>,
        now: Now,
    ) {
        self.permissions_hear_the_names();
        let why = match answer {
            Some(Answer::Refused { detail, .. }) => detail.as_deref().and_then(Why::of_detail),
            Some(Answer::Body(_)) | None => None,
        };
        let came = match answer {
            Some(Answer::Body(body)) => Came::Answer(body),
            Some(Answer::Refused { code, .. }) => Came::Refused(code, why.as_ref()),
            None => Came::NoAnswer,
        };
        if let Came::Refused(code, _) = came
            && is_a_code(code)
        {
            self.note_permissions(computer, PermissionsNote::NotPrepared(code.to_owned()));
        }
        let prepared = self.allowed.rules.prepared(id, came);
        if let Some(why) = prepared.unexpected {
            self.note_permissions(computer, PermissionsNote::AnswerUnreadable(why.to_string()));
        }
        if let Some(ask) = prepared.ask {
            self.waits_for_a_list(ask, now);
        }
        self.allowed.may_differ();
        self.settle(now);
    }

    /// What became of a revoke. It counts also when the page was left meanwhile.
    pub fn revoke_ended(
        &mut self,
        call: CallId,
        end: &RevokeEnd,
        computer: &ComputerKey,
        now: Now,
    ) {
        self.permissions_hear_the_names();
        let (heard, code) = match end {
            RevokeEnd::Answered(body) => (End::Answer(body), code_in(body)),
            RevokeEnd::Refused(code, why) => (End::Refused(code, why.as_ref()), Some(code.clone())),
            RevokeEnd::NotSent => (End::NotSent, None),
            RevokeEnd::NotKnown => (End::NotKnown, None),
        };
        let ended = self.allowed.rules.ended(call, heard);
        if let Some(code) = code.filter(|code| is_a_code(code)) {
            self.note_permissions(computer, PermissionsNote::NotRevoked(code));
        }
        if let Some(why) = ended.unexpected {
            self.note_permissions(computer, PermissionsNote::AnswerUnreadable(why.to_string()));
        }
        if let Some(ask) = ended.ask {
            self.waits_for_a_list(ask, now);
        }
        self.allowed.may_differ();
        self.settle(now);
    }

    /// An answer to an approval can allow or refuse something for good, and so can a page of a feature.
    pub fn permissions_may_differ(&mut self, computer: &ComputerKey, now: Now) {
        if self.is_read_for_them(computer)
            && let Some(id) = self.find(computer).map(|its| its.id)
        {
            self.tell(Event::MustRead(id, Thing::Permissions), now);
        }
    }

    pub fn permissions_went_back_seen(&mut self, seen: &SeenWentBack, answered: bool, now: Now) {
        if let Some(ask) = self.allowed.rules.went_back_seen_ended(seen, answered) {
            self.waits_for_a_list(ask, now);
        }
        self.allowed.may_differ();
        self.settle(now);
    }

    pub fn offers_went_back_seen(&mut self, computers: Vec<ComputerKey>) {
        if self.allowed.can_dismiss_went_back != computers {
            if self.allowed.rules.can_dismiss_went_back(&computers) {
                self.allowed.may_differ();
            }
            self.allowed.can_dismiss_went_back = computers;
        }
    }

    // The readings

    /// The rules want this list. [`settle`](Self::settle) has to follow.
    fn waits_for_a_list(&mut self, ask: Ask, now: Now) {
        let is_read = self.is_read_for_them(&ask.computer);
        let id = self.waits_quietly(ask, now);
        if let Some(id) = id.filter(|_| is_read) {
            let event = Event::MustRead(id, Thing::Permissions);
            self.events.push_back(event);
        }
    }

    /// The same without a reading of its own. `None` when the computer isn't paired: the rules forget it with that.
    fn waits_quietly(&mut self, ask: Ask, now: Now) -> Option<ComputerId> {
        let its = (self.computers.iter_mut()).find(|its| its.key == ask.computer)?;
        its.lists.waiting.push(Waiting {
            ask,
            until: now.steady.saturating_add(WAITS),
        });
        Some(its.id)
    }

    /// Has the rules wait for each computer without a session, so that they hear of its silence. A computer with one is read anyway.
    pub(super) fn wait_for_the_silent(&mut self, now: Now) {
        if !self.permissions_are_read() {
            return;
        }
        for its in &mut self.computers {
            let is_heard = its.session.is_some() || its.lists.is_silent;
            if is_heard || !self.allowed.shows(&its.key) || !its.lists.waiting.is_empty() {
                continue;
            }
            if let Some(ask) = self.allowed.rules.ask(&its.key) {
                its.lists.waiting.push(Waiting {
                    ask,
                    until: now.steady.saturating_add(WAITS),
                });
            }
        }
    }

    pub(super) fn read_permissions(
        &mut self,
        id: ReadingId,
        computer: ComputerId,
        patience: Millis,
        now: Now,
    ) {
        let Some((key, link, session)) = self.linked_computer(computer) else {
            return;
        };
        if !self.is_read_for_them(&key) {
            return self.events.push_back(Event::NothingToRead(id));
        }
        self.permissions_hear_the_names();
        let its = self.computers.iter_mut().find(|its| its.id == computer);
        let mut waiting = its.map_or_else(Vec::new, |its| {
            its.lists.is_silent = false;
            std::mem::take(&mut its.lists.waiting)
        });
        if waiting.is_empty() {
            let until = now.steady.saturating_add(WAITS);
            let ask = self.allowed.rules.ask(&key);
            waiting.extend(ask.map(|ask| Waiting { ask, until }));
        }
        // The newest knows best which list the phone has, and its answer is as good for all that have waited longer.
        let Some(params) = waiting.last().map(|newest| newest.ask.params.clone()) else {
            return self.events.push_back(Event::NothingToRead(id));
        };
        self.allowed.readings.insert(id, waiting);
        let reading = Reading {
            computer: key,
            thing: Thing::Permissions,
            link,
            session,
            asked_at: now.real,
            asked: None,
            board: None,
            begun: now.steady,
            page: None,
            next: None,
            then: None,
            pairing: None,
        };
        self.readings.insert(id, reading);
        self.order(Order::Read {
            reading: id,
            session,
            calls: vec![calls::read_permissions(params)],
            patience,
        });
    }

    /// Tells the rules how a reading has ended, for everything that it was for.
    ///
    /// The newest first: with it the rules know something newer than any of the others could have brought, and those change
    /// nothing more.
    fn permissions_hear(&mut self, mut asked: Vec<Waiting>, came: Came<'_>, now: Now) -> Taken {
        self.permissions_hear_the_names();
        self.allowed.may_differ();
        let rules = &mut self.allowed.rules;
        let Some(newest) = asked.pop() else {
            return Taken::default();
        };
        let taken = rules.heard_at(newest.ask.id, came, now);
        for older in asked {
            rules.heard_at(older.ask.id, Came::NoAnswer, now);
        }
        if taken.list_changed {
            self.allowed.unwritten.insert(newest.ask.computer);
            self.keep_the_lists(now);
        }
        taken
    }

    pub(super) fn permissions_answered(
        &mut self,
        id: ReadingId,
        computer: &ComputerKey,
        bodies: &[Vec<u8>],
        now: Now,
    ) {
        let asked = self.allowed.readings.remove(&id).unwrap_or_default();
        // Nobody can read an answer without a body, and that is what becomes of it.
        let body = bodies.first().map_or(&[][..], Vec::as_slice);
        let taken = self.permissions_hear(asked, Came::Answer(body), now);
        if let Some(its) = self.computers.iter_mut().find(|its| its.key == *computer) {
            its.lists.refused = None;
        }
        let event = match taken.unexpected {
            Some(why) => {
                self.note_permissions(computer, PermissionsNote::Unreadable(why.to_string()));
                // A list can have something odd in it and count all the same.
                match self.permissions_have_a_list_of(computer) {
                    true => Event::Answered(id),
                    false => Event::Failed(id),
                }
            }
            None => Event::Answered(id),
        };
        self.tell(event, now);
    }

    /// Whether the last reading of this computer has brought its list. Otherwise the rules say that it's silent.
    fn permissions_have_a_list_of(&self, computer: &ComputerKey) -> bool {
        let notes = self.allowed.rules.page().notes;
        let is_silent = |note: &phone_permissions::Note| matches!(note, phone_permissions::Note::Silent { computer: its, .. } if its.key == *computer);
        !notes.iter().any(is_silent)
    }

    /// Passes the code on, because one of them has a sentence of its own on the page, and the reason beside it.
    pub(super) fn permissions_refused(
        &mut self,
        (id, refusal): (ReadingId, Refusal),
        computer: &ComputerKey,
        (code, why): (&str, Option<&Why>),
        now: Now,
    ) {
        let asked = self.allowed.readings.remove(&id).unwrap_or_default();
        self.permissions_hear(asked, Came::Refused(code, why), now);
        if let Some(its) = self.computers.iter_mut().find(|its| its.key == *computer) {
            let is_new = its.lists.refused.as_deref() != Some(code);
            its.lists.refused = Some(code.to_owned());
            if is_new && is_a_code(code) {
                self.note_permissions(computer, PermissionsNote::NotShown(code.to_owned()));
            }
        }
        self.tell(Event::Refused(id, refusal), now);
    }

    /// A reading had its time and has ended without a word of the computer. What has waited for half a minute by then has waited
    /// in vain, and the rest goes with the next one. Otherwise a computer that never answers would never count as silent: the keeper
    /// begins the next reading at once.
    pub(super) fn permissions_were_waited_for(
        &mut self,
        id: ReadingId,
        computer: &ComputerKey,
        now: Now,
    ) {
        if let Some(asked) = self.allowed.readings.get_mut(&id) {
            let is_over = |one: &mut Waiting| one.until <= now.steady;
            for over in asked.extract_if(.., is_over) {
                (self.allowed.rules).heard_at(over.ask.id, Came::NoAnswer, now);
            }
            self.allowed.may_differ();
        }
        self.permissions_brought_nothing(id, computer);
    }

    /// A reading was given up, or its session has ended. What it was for goes with the next one.
    pub(super) fn permissions_brought_nothing(&mut self, id: ReadingId, computer: &ComputerKey) {
        let Some(mut asked) = self.allowed.readings.remove(&id) else {
            return;
        };
        if let Some(its) = self.computers.iter_mut().find(|its| its.key == *computer) {
            asked.append(&mut its.lists.waiting);
            its.lists.waiting = asked;
        }
    }

    // The names

    /// Tells the rules how the computers and the Fonsos are called now, and where each Fonso is.
    fn permissions_hear_the_names(&mut self) {
        if !std::mem::take(&mut self.allowed.names_are_old) {
            return;
        }
        let computers = self.views.computers().into_iter();
        let computers = computers.map(|(key, name, _)| Computer {
            // Never what the computer says of itself: this page signs, and the person decides by the name.
            machine: (self.find(&key)).and_then(|its| its.machine.as_deref().map(Into::into)),
            key,
            name: name.name.clone(),
            // Nobody reads the catalog of a computer yet. Until then a module is called by its id.
            modules: Arc::default(),
        });
        let computers: Vec<Computer> = computers.collect();
        // This page signs, too, so its names are those that count where something is allowed.
        let named = self.views.names_at_home().into_iter();
        let fonsos = named.map(|(id, name)| Fonso {
            on: self.views.computer_of(&id),
            id,
            name,
        });
        let fonsos: Vec<Fonso> = fonsos.collect();
        let allowed = &mut self.allowed;
        if allowed.computers != computers {
            allowed.computers.clone_from(&computers);
            allowed.rules.set_computers(computers);
            let _ = allowed
                .rules
                .can_dismiss_went_back(&allowed.can_dismiss_went_back);
            allowed.may_differ();
        }
        if allowed.fonsos != fonsos {
            allowed.fonsos.clone_from(&fonsos);
            allowed.rules.set_fonsos(fonsos);
            allowed.may_differ();
        }
    }

    // The time

    pub(super) fn permissions_wake_at(&self) -> Option<Millis> {
        let writes_at = (!self.allowed.unwritten.is_empty()).then_some(self.allowed.may_write_at);
        if !self.permissions_are_read() {
            return writes_at;
        }
        let is_due = |key: &ComputerKey| self.allowed.shows(key) && !self.allowed.reads_from(key);
        let computers = self.computers.iter().filter(|its| is_due(&its.key));
        let waiting = computers.flat_map(|its| its.lists.waiting.iter().map(|one| one.until));
        let times = [
            writes_at,
            self.allowed.changes_at,
            waiting.min(),
            self.the_starting_are_read_at(),
        ];
        times.into_iter().flatten().min()
    }

    /// When the rules want to look again at computers that are still starting. **A page of a feature doesn't count,** because it says nothing
    /// about them.
    fn the_starting_are_read_at(&self) -> Option<Millis> {
        let is_open = self.allowed.open.is_some() && self.permissions_are_read();
        is_open.then(|| self.allowed.rules.next_wake()).flatten()
    }

    /// Nothing but the time has come, and nothing else waits.
    pub(super) fn permissions_tick(&mut self, now: Now) {
        self.keep_the_lists(now);
        if !self.permissions_are_read() {
            return;
        }
        if self.allowed.changes_at.is_some_and(|at| at <= now.steady) {
            self.allowed.changes_at = None;
            self.allowed.is_old = true;
        }
        if self
            .the_starting_are_read_at()
            .is_some_and(|at| at <= now.steady)
        {
            // After some minutes the page says it otherwise, also when nothing is to be read.
            self.allowed.may_differ();
            for ask in self.allowed.rules.wake(now.steady) {
                self.waits_for_a_list(ask, now);
            }
        }
        for its in &mut self.computers {
            if !self.allowed.shows(&its.key) {
                // It waits until somebody looks at this computer again.
                continue;
            }
            if self.allowed.reads_from(&its.key) {
                // Its end decides. To the rules what is asked for later is always newer, so if they heard now that nothing has come,
                // they would throw away the older list that is just arriving.
                continue;
            }
            let is_over = |one: &mut Waiting| one.until <= now.steady;
            for over in its.lists.waiting.extract_if(.., is_over) {
                (self.allowed.rules).heard_at(over.ask.id, Came::NoAnswer, now);
                self.allowed.may_differ();
                its.lists.is_silent = its.session.is_none();
            }
        }
    }

    /// The phone's time of day was set. What ends at a moment may be over by it, or not any more.
    pub fn permissions_look_at_the_clock(&mut self) {
        self.allowed.is_old = true;
    }

    // The storage

    /// Has the lists written that have changed. Often a computer changes several things at once, and the page can stand open for long.
    fn keep_the_lists(&mut self, now: Now) {
        if self.allowed.unwritten.is_empty() || self.allowed.may_write_at > now.steady {
            return;
        }
        let changed = std::mem::take(&mut self.allowed.unwritten).into_iter();
        // One that was unpaired meanwhile has none.
        let lists = changed.filter_map(|key| Some((self.allowed.rules.to_keep(&key)?, key)));
        let lists: Vec<_> = lists.map(|(list, key)| (key, list)).collect();
        if !lists.is_empty() {
            self.allowed.may_write_at = now.steady.saturating_add(BETWEEN_WRITES);
            self.allowed.jobs.push(Job::KeepPermissions(lists));
        }
    }

    pub fn take_permission_jobs(&mut self) -> Vec<Job> {
        std::mem::take(&mut self.allowed.jobs)
    }

    fn note_permissions(&self, computer: &ComputerKey, note: PermissionsNote) {
        (self.record)(Note::Permissions(computer.clone(), note));
    }

    // The page

    pub fn permissions_use_language(&mut self, language: phone_feature::causes::Language) {
        self.allowed.rules.set_language(language);
        self.allowed.is_old = true;
    }

    /// Android checks the person in another way than before, and the buttons say how.
    pub fn permissions_name_the_check_anew(&mut self) {
        self.allowed.is_old = true;
    }

    /// Whether the page may be another one than the screen has. Never before the storage has spoken: otherwise it would say for a
    /// moment that nothing is known.
    pub fn permissions_have_news(&mut self) -> bool {
        if self.allowed.open.is_none() || self.allowed.kept != Kept::Read {
            return false;
        }
        self.permissions_hear_the_names();
        self.allowed.is_old
    }

    /// The screen has lost the page, or it begins anew.
    pub fn permissions_start_over(&mut self) {
        self.allowed.made = None;
        self.allowed.is_old = true;
    }

    /// Makes the page. `None` when it's the same as the last one. The facts of the features have the names and the language for the
    /// reasons that computers gave, and for what ends together.
    pub fn take_permissions(&mut self, now: Now, known: &Facts) -> Option<Batch> {
        let allowed = &mut self.allowed;
        let open = allowed.open.as_ref()?;
        allowed.is_old = false;
        let rules = &allowed.rules;
        let (mut shown, changes_at) = match &open.form {
            PermissionsForm::Holders => (PermissionsShown::Holders(rules.page()), None),
            PermissionsForm::Holder(holder) => {
                let page = rules.holder(holder, now.real);
                let changes_at = page.changes_at;
                (PermissionsShown::Holder(page), changes_at)
            }
            PermissionsForm::Search(text) => {
                let found = rules.search(text, now.real);
                let rows = found.iter().flat_map(|found| &found.rows);
                let ends = rows.filter_map(|row| row.ends.at);
                let changes_at = ends.filter(|at| *at > now.real).min();
                let around = rules.page();
                let found = PermissionsFound {
                    text: text.clone(),
                    found,
                    checked_at: around.checked_at,
                    notes: around.notes,
                    said: around.said,
                };
                (PermissionsShown::Search(found), changes_at)
            }
            PermissionsForm::Removal { .. } => (PermissionsShown::Question, None),
        };
        let cannot_sign = match (rules.asking(), &allowed.signer) {
            (Some(Asking::Sign(_)), None) => Some(NotHere::Preparing),
            (Some(Asking::Sign(_)), Some(signer)) => signer.key.clone().err(),
            _ => None,
        };
        let asking = rules.asking();
        let (words, ages_at) =
            wording::of_the_page(&mut shown, asking, cannot_sign.as_ref(), known, now);
        let left = changes_at.map(|at| at.saturating_sub(now.real));
        let changes_at = left.map(|left| now.steady.saturating_add(left));
        // How old the list is stands on the page, too, and changes with every minute at first.
        allowed.changes_at = changes_at.into_iter().chain(ages_at).min();
        let facts = PermissionsFacts {
            words,
            troubles: reasons::troubles(&shown, rules.asking(), known),
            headings: endings::headings(&shown, known),
            also_ends: endings::of_the_question(rules.asking(), known, now.real),
            warnings: endings::warnings(rules.asking(), known, now.real),
            shown,
            asking: rules.asking().cloned(),
            cannot_sign,
        };
        if allowed.made.as_ref() == Some(&facts) {
            return None;
        }
        allowed.made = Some(facts.clone());
        allowed.revision += 1;
        Some(Batch {
            view: View::Permissions,
            revision: allowed.revision,
            content: Content::Permissions(open.number, Box::new(facts)),
        })
    }
}
