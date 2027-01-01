//! "Always allow" for one tool, on all of the person's computers: what the computer prepares, the sheet, the signature, and the way of
//! the signed permission to the other computers.
//!
//! It lies between "Add" and the call that adds the rule. [`phone_signed`] reads what was prepared and makes the bytes that are signed.
//!
//! - **What the person hasn't read is never added.** A rule that counts on this computer only, although there are others, needs a second
//!   "Add", with the sentence about it on the screen. A rule for all computers needs the signature under the sheet.
//! - **A yes is about what stood on the screen in that session.** Each event is followed by a look at whether all of it is still so. If
//!   not, the question, the sheet, Android's check and the call that waits are taken back.
//! - **The rule goes to the other computers only when Service Connections has said that it counts,** and for exactly this permission.
//! - **After a doubt nothing goes again by itself.** The signed permission stays in memory while its draft is open, and only another
//!   "Add" sends the same bytes once more.

use std::sync::Arc;

use phone_merge::{ComputerKey, Millis};
use phone_permissions::{
    ComputerName, HolderKey, NotSigned, QuestionId, Sheet, SheetPart, SheetState, SignEnd,
    SignedChange, SigningId,
    phone_signed::{
        CantSign, ChoiceGrant, Clock, Now, OnlyNo, Place, PublicKey, RecordsToSign, ToPublish,
        ToolRule, ToolTarget, history_names, sign_confirmations, tool_rule,
    },
};
use phone_wire::services::PLEXUS;
use serde_json::value::RawValue;

use crate::{
    changes::{Change, End, Phase, Said, Wish},
    connections::{Ask, AskId, ChangeId, Connections, Open, Order, stamp},
    draft::{Draft, For, NewRule},
    json::{Members, Unexpected, raw_of_answer},
    overview::Identity,
    policies::EVERY,
    rows::{ChangeState, ConnectionKey, RuleEffect, Stamp, Standing},
    words::code,
};

pub(crate) const PREPARE: &str = "rules.prepare";
/// The computer doesn't offer `rules.prepare`. Then a rule is added as before, for this computer.
const NOT_OFFERED: &str = "unknown_method";
/// The service has changed the tool, or the person has taken the permission away, after they have read what they signed.
const GRANT_CHANGED: &str = "grant_changed";
/// With these codes Service Connections has done nothing and takes the same bytes a moment later, if the detail says so, too.
const LATER: [&str; 3] = ["signer_unknown", "resync_pending", "state_full"];
/// The pauses before they go again.
const PAUSES: [Millis; 3] = [1_000, 3_000, 5_000];

/// What this phone knows about a computer for a signature. None of it is said by the service that prepares the permission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Here {
    /// The computer, as the sheet calls it.
    pub computer: Arc<ComputerName>,
    /// The session. What the person has read in one doesn't count in the next.
    pub session: Option<u64>,
    /// `false` only when the computer surely doesn't offer `rules.prepare`. Then its rules count on it alone, as before.
    pub prepares: bool,
    /// Which machine it is, and this phone's names for the others and for the Fonsos.
    pub place: Place,
    /// The key with which this phone may sign for it now.
    pub signer: Option<PublicKey>,
    /// The second key registered for everyday permissions in this session.
    pub tap_key: Option<Box<PublicKey>>,
    /// By how much its clock is ahead of the steady one. `None` if nobody knows.
    pub ahead: Option<Millis>,
}

impl Here {
    fn key_for(&self, grant: &ChoiceGrant) -> Option<(Method, &PublicKey)> {
        self.session?;
        let strong = self.signer.as_ref()?;
        if grant.takes_a_tap()
            && let Some(tap) = self.tap_key.as_deref()
        {
            return Some((Method::Tap, tap));
        }
        Some((Method::Strong, strong))
    }
}

/// The rule of the draft would count on this computer only. The sentence for it stands beside the button, and "Add" adds the rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OnlyHere {
    /// From this moment on such a rule can count on all computers, in Unix milliseconds. `None` if that isn't known.
    pub from_ms: Option<Millis>,
    /// The person has seen the sheet for all computers for this very rule, and the computer doesn't offer that any more.
    pub was_shared: bool,
}

/// The question before a rule is added for all computers. It lies over the draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleSheet {
    /// The same sheet as for "Confirm…" on the page of the permissions, with one part.
    pub sheet: Sheet,
    /// The person has signed this rule already, and that didn't count any more: "This has changed meanwhile."
    pub has_changed: bool,
    /// The permission can be confirmed using the tap key registered in this session, without a separate check of the person.
    pub takes_a_tap: bool,
}

/// How far an "Always allow" for all computers is on its way. It says nothing about whether each of them has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleSharing {
    /// Nothing was added: what stood on the screen isn't so any more. "Add" prepares it anew.
    Outdated,
    /// Nothing was added: what the computer has prepared can't be read, or isn't this rule.
    CantConfirm,
    /// It's signed, and Service Connections hasn't said yet that it counts.
    Adding,
    /// Nobody knows whether Service Connections has added it, and it wasn't passed on. While the draft is open and "Add" can be tapped,
    /// that sends the same signed permission once more.
    AddNotKnown,
    /// It counts on this computer, and is on its way to the others.
    Publishing,
    /// This computer passes it on to the others.
    Published,
    /// It counts on this computer. It wasn't passed on, because the computer has refused that.
    NotPublished {
        /// The computer's code, for the record and not for the person.
        code: Option<Arc<str>>,
    },
    /// It counts on this computer. It surely wasn't passed on.
    PublishNotSent,
    /// It counts on this computer, and nobody knows whether it was passed on.
    PublishNotKnown,
}

/// Bytes to be signed.
#[derive(Clone, PartialEq, Eq)]
pub struct Signs(pub Vec<u8>);

/// Without the bytes. With a signature they are a permission, and belong into no log.
impl std::fmt::Debug for Signs {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.write_str("Signs(..)")
    }
}

/// A checked grant for one tap. Debug output omits the grant so permission details stay out of diagnostic logs.
#[derive(Clone, PartialEq, Eq)]
pub struct TapSigns(pub Box<ChoiceGrant>);

impl std::fmt::Debug for TapSigns {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.write_str("TapSigns(..)")
    }
}

/// A signed permission on its way to the other computers: the call of `fleet.record_publish`. It goes once.
#[derive(Clone, PartialEq, Eq)]
pub struct Publish {
    /// For [`Event::Published`](crate::Event::Published).
    pub id: ChangeId,
    /// The computer that passes it on.
    pub computer: ComputerKey,
    /// The parameters, as JSON.
    pub params: String,
    /// On the steady clock: from this moment on no computer takes it in any more.
    pub until: Millis,
}

/// Without the parameters, which hold the signature.
impl std::fmt::Debug for Publish {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(to, "Publish({:?})", self.id)
    }
}

/// How a change that was tapped gets to the computer. Everything but a new "Always allow" goes [`Plain`](Self::Plain).
#[derive(Debug, Default)]
pub(crate) enum Way {
    /// As it is, after a look at the list. It leaves also when its reader has left.
    #[default]
    Plain,
    /// The same, but it's a rule that counts on this computer only, and the person has read that in this session.
    Noted(u64),
    /// The computer is asked how far the rule reaches.
    Asks {
        has_changed: bool,
        /// In which session it was asked.
        session: Option<u64>,
    },
    /// The person reads the sheet.
    Review(Box<Review>),
    Signed(Box<Signed>),
}

/// The tool that was chosen in the draft. It's never taken from what the computer prepares.
#[derive(Clone, Debug)]
struct Target {
    package: Arc<str>,
    fonso: Arc<str>,
    action: Arc<str>,
}

/// A permission with everything that the person reads of it.
#[derive(Clone, Debug)]
struct Reviewed {
    target: Target,
    reply: Box<RawValue>,
    grant: ChoiceGrant,
    computer: Arc<ComputerName>,
    fonso: (Option<Arc<str>>, bool),
    session: u64,
}

#[derive(Debug)]
struct Signing {
    id: SigningId,
    records: RecordsToSign,
    /// A clock correction while signing may shorten the delivery window, but not lengthen it.
    ahead: Millis,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Method {
    Strong,
    Tap,
}

#[derive(Clone, Debug)]
struct SigningKey {
    method: Method,
    public: PublicKey,
}

#[derive(Debug)]
pub(crate) struct Review {
    its: Reviewed,
    shown: RuleSheet,
    /// A strong sheet can be shown before its first key is ready.
    key: Option<SigningKey>,
    signing: Option<Signing>,
}

#[derive(Debug)]
pub(crate) struct Signed {
    its: Reviewed,
    key: SigningKey,
    publish: ToPublish,
    /// On the steady clock. It only ever comes nearer.
    deadline: Millis,
    /// How often it went again after a refusal.
    tries: usize,
    /// It has been sent, and nobody knows what became of it.
    is_uncertain: bool,
}

/// The sentence beside the button of the draft, and for which rule and session it stands there.
#[derive(Debug)]
pub(crate) struct Noted {
    rule: NewRule,
    draft: u64,
    session: u64,
    says: OnlyHere,
}

/// What became of the last rule for all computers of a connection.
#[derive(Debug)]
pub(crate) struct Passing {
    identity: Arc<Identity>,
    state: RuleSharing,
    /// The number of the call that passes it on, and the ids of its records.
    out: Option<(u64, Vec<String>)>,
}

/// Why something of an "Always allow" is taken back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fate {
    /// The person has left it or wants another rule.
    Left,
    /// It isn't so any more.
    Outdated,
}

/// The two clocks of the phone.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Clocks {
    pub steady: Millis,
    pub real: Millis,
}

impl Target {
    /// `None` for each rule that no signed permission can be about: for every Fonso or every action, and with an address or a site.
    fn of(rule: &NewRule, identity: &Identity) -> Option<Self> {
        let For::Fonso(fonso) = &rule.who else {
            return None;
        };
        let is_one = rule.effect == RuleEffect::Allow
            && rule.target.is_none()
            && *rule.action != *EVERY
            && !rule.action.is_empty();
        is_one.then_some(())?;
        Some(Self {
            package: identity.plugin.clone()?,
            fonso: fonso.clone(),
            action: rule.action.clone(),
        })
    }

    fn borrowed(&self) -> ToolTarget<'_> {
        ToolTarget {
            package: &self.package,
            fonso: &self.fonso,
            action: &self.action,
        }
    }
}

/// What this phone calls the Fonso, and whether its id has to stand beside that.
fn called(fonso: &str, place: &Place) -> (Option<Arc<str>>, bool) {
    let mut own = place.own_fonsos.iter();
    let name = own.find(|its| its.agent_id == fonso);
    let name: Option<Arc<str>> = name.map(|its| its.name.as_str().into());
    let needs_id = place.fonso(fonso, name.as_deref()).needs_id;
    (name, needs_id)
}

impl Reviewed {
    /// Whether the same bytes would be signed and the same stands on the sheet, with everything that this phone knows now.
    fn is_so(&self, here: &Here) -> bool {
        let read = tool_rule(&self.reply, Some(self.target.borrowed()), &here.place);
        matches!(read, Ok(ToolRule::Shared(grant)) if *grant == self.grant)
            && self.computer == here.computer
            && self.fonso == called(&self.target.fonso, &here.place)
    }

    fn sheet(&self, id: QuestionId) -> Sheet {
        Sheet {
            id,
            change: SignedChange::Confirm,
            computer: self.computer.clone(),
            holder: HolderKey::Fonso((&*self.target.fonso).into()),
            holder_name: self.fonso.0.clone(),
            needs_id: self.fonso.1,
            parts: vec![SheetPart::of(&self.grant)],
            belongs_together: false,
            waiting: None,
            left_out: Vec::new(),
            asks_again: false,
            counts_again: Vec::new(),
            not_known: Vec::new(),
            state: SheetState::Ready,
        }
    }
}

impl SigningKey {
    fn registered<'a>(&self, here: &'a Here) -> Option<&'a PublicKey> {
        match self.method {
            Method::Strong => here.signer.as_ref(),
            Method::Tap => here.tap_key.as_deref(),
        }
    }

    fn can_use(&self, here: &Here) -> bool {
        here.session.is_some()
            && here.signer.is_some()
            && self.registered(here) == Some(&self.public)
    }
}

impl Review {
    fn has_same_method_and_key(&self, here: &Here) -> bool {
        here.key_for(&self.its.grant) == self.key.as_ref().map(|key| (key.method, &key.public))
    }
}

impl Signed {
    /// The call number identifies the signed request. The row id is opaque: when two phones grant
    /// the same permission, the list can show the other phone's grant for both.
    fn is_confirmed(&self, answer: &Members<'_>) -> Option<(Arc<str>, bool)> {
        if self.publish.ids.len() != 1 || answer.has("error") || answer.has("result") {
            return None;
        }
        let was_there = match answer.text("outcome")?.as_str() {
            "added" => false,
            "unchanged" => true,
            _ => return None,
        };
        let rule = answer.id("rule_id")?;
        (answer.flag("shared") == Some(true)).then_some((rule, was_there))
    }

    /// Whether the same bytes may go once more. That needs the computer's own clock, because the phone's can be wrong by hours.
    fn may_go_again(&self, here: Option<&Here>, now: Clocks) -> bool {
        here.is_some_and(|here| here.ahead.is_some() && self.key.can_use(here))
            && now.steady < self.deadline
    }
}

impl Way {
    pub(crate) fn is_plain(&self) -> bool {
        matches!(self, Self::Plain)
    }

    /// Whether the computer asks the person at the end of this way.
    pub(crate) fn may_ask(&self) -> bool {
        matches!(self, Self::Plain | Self::Noted(_))
    }

    pub(crate) fn container(&self) -> Option<&str> {
        match self {
            Self::Signed(signed) => signed.publish.containers.first().map(String::as_str),
            _ => None,
        }
    }

    /// The moment on the steady clock from which on it mustn't leave any more.
    pub(crate) fn until(&self) -> Option<Millis> {
        match self {
            Self::Signed(signed) => Some(signed.deadline),
            _ => None,
        }
    }

    fn session(&self) -> Option<u64> {
        match self {
            Self::Plain => None,
            Self::Noted(session) => Some(*session),
            Self::Asks { session, .. } => *session,
            Self::Review(review) => Some(review.its.session),
            Self::Signed(signed) => Some(signed.its.session),
        }
    }

    fn is_uncertain(&self) -> bool {
        matches!(self, Self::Signed(signed) if signed.is_uncertain)
    }
}

impl Open {
    /// For the button of the draft. It's another one after each try, so that a tap from before never adds what has come meanwhile.
    pub(crate) fn stamp_of(&self, draft: &Draft, rule: &NewRule) -> Stamp {
        stamp(&(draft.id, rule, self.turn))
    }
}

/// Where a queued change can start. The connection may turn over between dispatch and the network write.
pub enum SendOn {
    /// No session-specific decision was required.
    Pairing,
    /// Only the connection whose offer was reviewed.
    Session(u64),
}

impl Connections {
    // What the page shows

    /// The sentence beside the button of the draft: this rule would count on this computer only.
    pub fn only_here(&self) -> Option<OnlyHere> {
        Some(self.open.as_ref()?.only_here.as_ref()?.says)
    }

    /// The question before the rule of the draft is added for all computers.
    pub fn rule_sheet(&self) -> Option<&RuleSheet> {
        let change = self.changes.get(&self.open.as_ref()?.key)?;
        match &change.way {
            Way::Review(review) => Some(&review.shown),
            _ => None,
        }
    }

    /// What became of the last "Always allow" for all computers.
    pub fn sharing(&self) -> Option<&RuleSharing> {
        let open = self.open.as_ref()?;
        let passing = self.sharings.get(&open.key)?;
        (open.identity.as_ref() == Some(&passing.identity)).then_some(&passing.state)
    }

    /// Whether a change that was ordered may still leave. The caller asks right before that, because it can have waited for its turn or
    /// for a session.
    pub fn may_dispatch(&self, id: ChangeId) -> bool {
        self.send_on(id, self.now.steady).is_some()
    }

    /// Check the actual handoff time, not just the time of the last event the page received.
    /// `None` cancels a stale or withdrawn call before it can enter the network queue.
    pub fn send_on(&self, id: ChangeId, steady: Millis) -> Option<SendOn> {
        let (key, change) = self
            .changes
            .iter()
            .find(|(_, change)| change.phase == Phase::Out(id.0) && !change.is_void)?;
        let Some(session) = change.way.session() else {
            return Some(SendOn::Pairing);
        };
        let here = self.here.get(&key.computer)?;
        if here.session != Some(session) {
            return None;
        }
        if let Way::Signed(signed) = &change.way
            && (steady.max(self.now.steady) >= signed.deadline || !signed.key.can_use(here))
        {
            return None;
        }
        Some(SendOn::Session(session))
    }

    pub(crate) fn is_publishing(&self, key: &ConnectionKey) -> bool {
        self.sharings
            .get(key)
            .is_some_and(|passing| passing.out.is_some())
    }

    /// Whether the signed permission of an uncertain try, if there's one for this draft, could go once more now.
    pub(crate) fn may_try_again(&self) -> bool {
        let Some(open) = &self.open else {
            return false;
        };
        let here = self.here.get(&open.key.computer);
        match self.changes.get(&open.key).map(|change| &change.way) {
            Some(Way::Signed(signed)) => signed.may_go_again(here, self.now),
            _ => true,
        }
    }

    /// Something new about the signed permission of this connection, if there's one.
    pub(crate) fn passes(&mut self, key: &ConnectionKey, state: RuleSharing) {
        if let Some(passing) = self.sharings.get_mut(key) {
            passing.state = state;
        }
    }

    fn says(&mut self, key: &ConnectionKey, identity: &Arc<Identity>, state: RuleSharing) {
        let passing = Passing {
            identity: identity.clone(),
            state,
            out: None,
        };
        self.sharings.insert(key.clone(), passing);
    }

    // What happens around it

    pub(crate) fn knows_here(&mut self, here: Here) {
        let computer = here.computer.key.clone();
        if self.here.get(&computer) == Some(&here) {
            return;
        }
        for (key, change) in &mut self.changes {
            if key.computer != computer {
                continue;
            }
            match &mut change.way {
                Way::Review(review) if here.session == Some(review.its.session) => {
                    // A strong sheet with no key yet can become ready without changing what the person read.
                    if review.key.is_none()
                        && let Some((Method::Strong, public)) = here.key_for(&review.its.grant)
                    {
                        review.key = Some(SigningKey {
                            method: Method::Strong,
                            public: public.clone(),
                        });
                    }
                    if let Some(signing) = &mut review.signing
                        && let Some(ahead) = here.ahead
                    {
                        signing.ahead = signing.ahead.max(ahead);
                    }
                }
                Way::Signed(signed) => {
                    if let Some(ahead) = here.ahead.filter(|_| here.session.is_some()) {
                        let until = signed.publish.deliver_until_ms.saturating_sub(ahead);
                        signed.deadline = signed.deadline.min(until);
                    }
                }
                _ => {}
            }
        }
        self.here.insert(computer.clone(), here);
        self.here_is_new = Some(computer);
    }

    /// Looks whether everything of an "Always allow" that the person has read, or is waiting for, is still so. It comes behind each event.
    pub(crate) fn minds_the_rule(&mut self) {
        let is_new = self.here_is_new.take();
        self.minds_the_note();
        let on_the_way = |(_, change): &(&ConnectionKey, &Change)| !change.way.is_plain();
        let keys: Vec<ConnectionKey> = (self.changes.iter().filter(on_the_way))
            .map(|(key, _)| key.clone())
            .collect();
        for key in keys {
            let looks_closer = is_new.as_ref() == Some(&key.computer);
            if let Some(fate) = self.fate(&key, looks_closer) {
                self.takes_back(&key, fate);
            } else if self.front.is_none() {
                self.ends_the_check(&key);
            }
        }
    }

    fn minds_the_note(&mut self) {
        let Some(open) = &mut self.open else {
            return;
        };
        let session = (self.here.get(&open.key.computer)).and_then(|here| here.session);
        let list = open.policies.content.as_ref();
        let is_so = |noted: &mut Noted| {
            let draft = open.draft.as_ref().filter(|its| its.id == noted.draft);
            let rule = draft.zip(list).and_then(|(draft, list)| draft.rule(list));
            open.standing == Standing::Here
                && session == Some(noted.session)
                && rule.as_ref() == Some(&noted.rule)
        };
        if open.only_here.take_if(|noted| !is_so(noted)).is_some() {
            open.turn += 1;
        }
    }

    /// `None` as long as it's still so.
    fn fate(&self, key: &ConnectionKey, looks_closer: bool) -> Option<Fate> {
        let change = self.changes.get(key)?;
        let Wish::Add { rule, draft } = &change.wish else {
            return None;
        };
        if matches!(change.phase, Phase::Reads(..)) {
            return None;
        }
        let Some(open) = self.open.as_ref().filter(|open| open.key == *key) else {
            return Some(Fate::Left);
        };
        let Some(its) = open.draft.as_ref().filter(|its| its.id == *draft) else {
            return Some(Fate::Left);
        };
        if open.identity.as_ref() != Some(&change.identity) {
            return Some(Fate::Left);
        }
        let here = self.here.get(&key.computer);
        let now = open
            .policies
            .content
            .as_ref()
            .map(|list| its.rule(list).as_ref() == Some(rule));
        let is_read_the_same =
            |its: &Reviewed| !looks_closer || here.is_some_and(|here| its.is_so(here));
        if let Phase::Over(_) = change.phase {
            // Nobody has to be there for a signed permission that waits for another "Add". It goes when it can't be the same any more.
            let Way::Signed(signed) = &change.way else {
                return None;
            };
            let is_other_key = here
                .and_then(|here| signed.key.registered(here))
                .is_some_and(|public| *public != signed.key.public);
            let stays = now != Some(false)
                && is_read_the_same(&signed.its)
                && !is_other_key
                && self.now.steady < signed.deadline;
            return (!stays).then_some(Fate::Outdated);
        }
        let session = here.and_then(|here| here.session);
        let is_there = open.standing == Standing::Here
            && now == Some(true)
            && change.way.session().is_none_or(|its| session == Some(its));
        let is_so = match &change.way {
            Way::Plain | Way::Noted(_) | Way::Asks { .. } => true,
            Way::Review(review) => {
                is_read_the_same(&review.its)
                    && here.is_some_and(|here| review.has_same_method_and_key(here))
            }
            Way::Signed(signed) => {
                // Nothing begins unseen, and nothing goes with a key that this computer doesn't take from this phone now.
                self.front.is_some()
                    && is_read_the_same(&signed.its)
                    && here.is_some_and(|here| signed.key.can_use(here))
            }
        };
        (!is_there || !is_so).then_some(Fate::Outdated)
    }

    /// Nobody looks at Android's check any more. The sheet stays, and the person can say yes once more.
    fn ends_the_check(&mut self, key: &ConnectionKey) {
        if let Some(change) = self.changes.get_mut(key)
            && let Way::Review(review) = &mut change.way
            && let Some(signing) = review.signing.take()
        {
            review.shown.sheet.state = SheetState::Ready;
            self.orders.push(Order::EndSign(signing.id));
        }
    }

    fn takes_back(&mut self, key: &ConnectionKey, fate: Fate) {
        self.ends_the_check(key);
        let Some(change) = self.changes.get_mut(key) else {
            return;
        };
        match &change.phase {
            Phase::Over(_) => {
                // What nobody knows stays on the page. Only the bytes go.
                change.way = Way::Plain;
                if let Some(open) = &mut self.open {
                    open.turn += 1;
                }
                return;
            }
            Phase::Out(_) => {
                // It may be under way already. If it isn't, `may_dispatch` holds it back.
                change.is_void = true;
                return;
            }
            Phase::Prepares(ask) => {
                self.orders.push(Order::Forget(AskId(*ask)));
            }
            Phase::Looks(_) | Phase::Reviews | Phase::Waits | Phase::Reads(..) => {}
        }
        if fate == Fate::Left && !change.way.is_uncertain() {
            self.changes.remove(key);
            self.sharings.remove(key);
            if let Some(open) = self.open.as_mut().filter(|open| open.key == *key) {
                open.turn += 1;
            }
            return;
        }
        self.is_not_sent(key, true);
    }

    /// A computer isn't paired any more.
    pub(crate) fn takes_back_all_of(&mut self, computer: &ComputerKey) {
        let is_its = |(key, change): &(&ConnectionKey, &Change)| {
            key.computer == *computer && !change.way.is_plain()
        };
        let keys: Vec<ConnectionKey> = (self.changes.iter().filter(is_its))
            .map(|(key, _)| key.clone())
            .collect();
        for key in keys {
            self.takes_back(&key, Fate::Left);
        }
    }

    /// The connection of a change is gone, or it's another one now. A signed rule that is out can be there already, and only its end says
    /// so: then it still goes to the other computers.
    pub(crate) fn has_nobody(&mut self, key: &ConnectionKey) {
        let Some(change) = self.changes.get_mut(key) else {
            return;
        };
        if matches!(
            (&change.phase, &change.way),
            (Phase::Out(_), Way::Signed(_))
        ) {
            change.is_void = true;
            return;
        }
        let is_uncertain = change.way.is_uncertain();
        self.changes.remove(key);
        match is_uncertain {
            true => self.passes(key, RuleSharing::AddNotKnown),
            false => self.forgets_what_was_shared(key),
        }
    }

    /// Nothing has left. If the same permission has been sent before, nobody knows more about that than before.
    pub(crate) fn is_not_sent(&mut self, key: &ConnectionKey, is_outdated: bool) {
        let Some(change) = self.changes.get_mut(key) else {
            return;
        };
        let identity = change.identity.clone();
        change.is_void = false;
        if change.way.is_uncertain() {
            self.is_over(key, ChangeState::NotKnown);
            return self.says(key, &identity, RuleSharing::AddNotKnown);
        }
        let was_plain = change.way.is_plain();
        change.way = Way::Plain;
        self.is_over(key, ChangeState::NotSent);
        if is_outdated {
            self.says(key, &identity, RuleSharing::Outdated);
        } else if !was_plain {
            self.sharings.remove(key);
        }
    }

    /// The phone was locked. Whoever opens it may be somebody else, so every yes that hasn't left is gone.
    pub(crate) fn is_locked(&mut self) {
        let keys: Vec<ConnectionKey> = self.changes.keys().cloned().collect();
        for key in keys {
            let change = &self.changes[&key];
            match &change.way {
                Way::Plain => {}
                Way::Review(_) => self.ends_the_check(&key),
                _ if matches!(change.phase, Phase::Over(_) | Phase::Reads(..)) => {}
                Way::Noted(_) | Way::Asks { .. } | Way::Signed(_) => {
                    self.takes_back(&key, Fate::Outdated);
                }
            }
        }
    }

    // From "Add" to the sheet

    /// How the rule of the draft gets to the computer, when "Add" is tapped now.
    pub(crate) fn way_of(&mut self, rule: &NewRule, draft: u64) -> Way {
        let asks = Way::Asks {
            has_changed: false,
            session: None,
        };
        let Some(open) = self
            .open
            .as_mut()
            .filter(|_| rule.effect == RuleEffect::Allow)
        else {
            return Way::Plain;
        };
        let here = self.here.get(&open.key.computer);
        let session = here.and_then(|here| here.session);
        open.turn += 1;
        let noted = open.only_here.take();
        let is_it = |wish: &Wish| matches!(wish, Wish::Add { rule: its, draft: of } if its == rule && *of == draft);
        if let Some(change) = self.changes.get_mut(&open.key)
            && is_it(&change.wish)
            && let (Way::Signed(signed), Some(session)) = (&mut change.way, session)
        {
            signed.its.session = session;
            return std::mem::take(&mut change.way);
        }
        if let Some(noted) = noted {
            let ahead = here.and_then(|here| here.ahead);
            let now = ahead.map_or(self.now.real, |ahead| self.now.steady.saturating_add(ahead));
            // By now it could count on all computers.
            let is_past = noted.says.from_ms.is_some_and(|from| from <= now);
            return if is_past {
                asks
            } else {
                Way::Noted(noted.session)
            };
        }
        let is_older = here.is_some_and(|here| here.session.is_some() && !here.prepares);
        if is_older && !open.shown_shared.contains(rule) {
            return Way::Plain;
        }
        asks
    }

    /// The connection is still the one on the screen. Now the computer says how far the rule would reach.
    pub(crate) fn prepares(&mut self, key: &ConnectionKey) {
        let session = (self.here.get(&key.computer)).and_then(|here| here.session);
        let Some(change) = self.changes.get(key) else {
            return;
        };
        let params = change.wish.params(&key.id, None);
        let id = AskId(self.next_number());
        self.orders.push(Order::Prepare(Ask {
            id,
            computer: key.computer.clone(),
            service: PLEXUS,
            operation: PREPARE,
            params,
            is_for_a_change: true,
        }));
        if let Some(change) = self.changes.get_mut(key) {
            change.phase = Phase::Prepares(id.0);
            if let Way::Asks { session: its, .. } = &mut change.way {
                *its = session;
            }
        }
    }

    pub(crate) fn prepared(&mut self, id: AskId, end: End<'_>) {
        let found = (self.changes.iter()).find(|(_, change)| change.phase == Phase::Prepares(id.0));
        let Some((key, change)) = found else {
            return;
        };
        let (key, identity) = (key.clone(), change.identity.clone());
        // Another session has begun, or the computer has fallen silent. The next look says so, too.
        if self.fate(&key, false).is_some() {
            return self.is_not_sent(&key, true);
        }
        let refused_inside;
        let end = match end {
            End::Answer(body) => match refusal_inside(body) {
                Some(refusal) => {
                    refused_inside = refusal;
                    let (code, detail, message) = &refused_inside;
                    End::Refused {
                        code,
                        detail: detail.as_deref(),
                        message: message.as_deref(),
                    }
                }
                None => end,
            },
            end => end,
        };
        let reply = match end {
            End::NotSent | End::NotKnown => return self.is_not_sent(&key, false),
            End::Refused { code, .. } if code == NOT_OFFERED => {
                return self.counts_here(&key, None);
            }
            End::Refused { .. } => {
                if let Some(change) = self.changes.get_mut(&key) {
                    change.way = Way::Plain;
                }
                self.sharings.remove(&key);
                return self.is_refused(&key, end);
            }
            End::Answer(body) => raw_of_answer(body).map(ToOwned::to_owned),
        };
        match self.reads_the_reply(&key, reply) {
            Ok(Read::OnlyHere(note)) => self.counts_here(&key, note),
            Ok(Read::Shared(its)) => self.asks_the_person(&key, *its),
            Err(why) => {
                self.records(&key.computer, PREPARE, Unexpected::new(format!("{why:?}")));
                self.is_over(
                    &key,
                    ChangeState::Refused(crate::Refused::Other { code: None }),
                );
                if let Some(change) = self.changes.get_mut(&key) {
                    change.way = Way::Plain;
                }
                self.says(&key, &identity, RuleSharing::CantConfirm);
            }
        }
    }

    fn reads_the_reply(
        &self,
        key: &ConnectionKey,
        reply: Option<Box<RawValue>>,
    ) -> Result<Read, OnlyNo> {
        let reply = reply.ok_or(OnlyNo::Unreadable("records"))?;
        let change = &self.changes[key];
        let Wish::Add { rule, .. } = &change.wish else {
            return Err(OnlyNo::Contradiction("action"));
        };
        let here = self.here.get(&key.computer);
        let (Some(here), Some(session)) = (here, change.way.session()) else {
            // Nobody can say which computers it's about.
            return Err(OnlyNo::Unreadable("computers"));
        };
        let target = Target::of(rule, &change.identity);
        let read = tool_rule(&reply, target.as_ref().map(Target::borrowed), &here.place)?;
        Ok(match read {
            ToolRule::ThisComputerOnly => Read::OnlyHere(None),
            ToolRule::StaysHere { from_ms } => Read::OnlyHere(Some(from_ms)),
            ToolRule::Shared(grant) => {
                let target = target.ok_or(OnlyNo::Contradiction("action"))?;
                Read::Shared(Box::new(Reviewed {
                    fonso: called(&target.fonso, &here.place),
                    computer: here.computer.clone(),
                    grant: *grant,
                    target,
                    reply,
                    session,
                }))
            }
        })
    }

    /// The rule would count on this computer only. `stays` is there when the computer wants that said, with the moment from which on it's
    /// otherwise.
    fn counts_here(&mut self, key: &ConnectionKey, stays: Option<Option<Millis>>) {
        let Some(change) = self.changes.get_mut(key) else {
            return;
        };
        let (Wish::Add { rule, draft }, Some(open)) = (&change.wish, &mut self.open) else {
            return;
        };
        let was_shared = open.shown_shared.contains(rule);
        if stays.is_none() && !was_shared {
            // Nothing is to be said about computers, and nothing else was ever shown. So the tap adds it, as before.
            change.way = Way::Plain;
            return self.goes_out(key);
        }
        let Some(session) = change.way.session() else {
            return self.is_not_sent(key, true);
        };
        open.turn += 1;
        open.only_here = Some(Noted {
            rule: rule.clone(),
            draft: *draft,
            session,
            says: OnlyHere {
                from_ms: stays.flatten(),
                was_shared,
            },
        });
        self.changes.remove(key);
        self.sharings.remove(key);
    }

    fn asks_the_person(&mut self, key: &ConnectionKey, its: Reviewed) {
        let id = QuestionId(self.next_number());
        let Some(change) = self.changes.get_mut(key) else {
            return;
        };
        let signing_key = self
            .here
            .get(&key.computer)
            .and_then(|here| here.key_for(&its.grant))
            .map(|(method, public)| SigningKey {
                method,
                public: public.clone(),
            });
        if let (Wish::Add { rule, .. }, Some(open)) = (&change.wish, &mut self.open) {
            open.shown_shared.insert(rule.clone());
        }
        let has_changed = matches!(change.way, Way::Asks { has_changed, .. } if has_changed);
        change.phase = Phase::Reviews;
        change.way = Way::Review(Box::new(Review {
            shown: RuleSheet {
                sheet: its.sheet(id),
                has_changed,
                takes_a_tap: signing_key
                    .as_ref()
                    .is_some_and(|key| key.method == Method::Tap),
            },
            its,
            key: signing_key,
            signing: None,
        }));
        self.sharings.remove(key);
    }

    // The signature

    /// The sheet with this id, on the open page.
    fn review(&mut self, sheet: QuestionId) -> Option<(ConnectionKey, &mut Review)> {
        let key = self.open.as_ref()?.key.clone();
        match &mut self.changes.get_mut(&key)?.way {
            Way::Review(review) if review.shown.sheet.id == sheet => Some((key, review)),
            _ => None,
        }
    }

    pub(crate) fn closes_the_sheet(&mut self, sheet: QuestionId) {
        if let Some((key, _)) = self.review(sheet) {
            self.takes_back(&key, Fate::Left);
        }
    }

    /// The person has said yes to this sheet.
    pub(crate) fn signs(&mut self, sheet: QuestionId) {
        if self.front.is_none() {
            return;
        }
        let id = SigningId(self.next_number());
        let clocks = self.now;
        let Some(open) = &self.open else {
            return;
        };
        if self.fate(&open.key, false).is_some() {
            return;
        }
        let ahead = self
            .here
            .get(&open.key.computer)
            .and_then(|here| here.ahead);
        let now = match ahead {
            Some(ahead) => Now {
                ms: clocks.steady.saturating_add(ahead),
                by: Clock::Computer,
            },
            None => Now {
                ms: clocks.real,
                by: Clock::Phone,
            },
        };
        let Some((computer, review)) = self.review(sheet).filter(|(_, its)| its.signing.is_none())
        else {
            return;
        };
        let Some(key) = &review.key else {
            return;
        };
        let grants = std::slice::from_ref(&review.its.grant);
        match sign_confirmations(grants, key.public.fingerprint(), now) {
            Ok(records) => {
                let order = match key.method {
                    Method::Strong => Order::Sign(id, Signs(records.bytes().to_vec())),
                    Method::Tap => Order::SignByTap {
                        id,
                        computer: computer.computer,
                        session: review.its.session,
                        grant: TapSigns(Box::new(review.its.grant.clone())),
                    },
                };
                review.shown.sheet.state = SheetState::Signing;
                review.signing = Some(Signing {
                    id,
                    records,
                    ahead: ahead.unwrap_or_else(|| clocks.real.saturating_sub(clocks.steady)),
                });
                self.orders.push(order);
            }
            Err(why) => {
                review.shown.sheet.state = SheetState::NotSigned(match why {
                    CantSign::Time(state) => NotSigned::Time(state),
                    _ => NotSigned::NotPossible,
                });
            }
        }
    }

    /// The signature has come back. The end of one that was taken back does nothing.
    pub(crate) fn signed(&mut self, id: SigningId, end: SignEnd<'_>) {
        let clocks = self.now;
        let Some(key) = self.open.as_ref().map(|open| open.key.clone()) else {
            return;
        };
        if self.fate(&key, false).is_some() {
            return;
        }
        let ahead = self.here.get(&key.computer).and_then(|here| here.ahead);
        let Some(change) = self.changes.get_mut(&key) else {
            return;
        };
        let Way::Review(review) = &mut change.way else {
            return;
        };
        let Some(signing_key) = &review.key else {
            return;
        };
        let Some(signing) = review.signing.take_if(|signing| signing.id == id) else {
            return;
        };
        let made = match end {
            SignEnd::Signature(signature) => {
                let names = history_names(&review.its.reply);
                (signing.records)
                    .publish(signature, &signing_key.public, names.as_ref())
                    .map_err(|_| NotSigned::NotPossible)
            }
            SignEnd::NotVerified => Err(NotSigned::NotVerified),
            SignEnd::NotPossible => Err(NotSigned::NotPossible),
        };
        let publish = match made {
            Ok(publish) => publish,
            Err(why) => {
                review.shown.sheet.state = SheetState::NotSigned(why);
                return;
            }
        };
        // Without the computer's clock the phone's own has to do, as for the signature itself.
        let ahead = ahead
            .unwrap_or_else(|| clocks.real.saturating_sub(clocks.steady))
            .max(signing.ahead);
        let identity = change.identity.clone();
        change.way = Way::Signed(Box::new(Signed {
            its: review.its.clone(),
            key: signing_key.clone(),
            deadline: publish.deliver_until_ms.saturating_sub(ahead),
            publish,
            tries: 0,
            is_uncertain: false,
        }));
        self.looks_once_more(&key);
        self.says(&key, &identity, RuleSharing::Adding);
    }

    /// The sheet can have been open for minutes, so the list says once more whose sign-in it is.
    fn looks_once_more(&mut self, key: &ConnectionKey) {
        let number = self.ask_for_a_change(&key.computer);
        if let Some(change) = self.changes.get_mut(key) {
            change.phase = Phase::Looks(number);
        }
    }

    pub(crate) fn has_waited(&mut self) {
        let waits = |(_, change): &(&ConnectionKey, &Change)| change.phase == Phase::Waits;
        let key = self.changes.iter().find(waits).map(|(key, _)| key.clone());
        if let Some(key) = key {
            self.looks_once_more(&key);
        }
    }

    // Afterwards

    /// The end of a signed call.
    pub(crate) fn a_signed_call_ended(&mut self, key: &ConnectionKey, end: End<'_>) {
        let is_so = self.fate(key, false).is_none();
        let Some(change) = self.changes.get_mut(key) else {
            return;
        };
        let was_void = std::mem::take(&mut change.is_void);
        let identity = change.identity.clone();
        let Way::Signed(signed) = &mut change.way else {
            return;
        };
        match end {
            End::NotSent => self.is_not_sent(key, was_void),
            End::NotKnown => self.nobody_knows(key, &identity),
            End::Answer(body) => {
                let answer = Members::of_answer(body);
                if let Some(refusal) = refusal_inside(body) {
                    let (code, detail, message) = &refusal;
                    let end = End::Refused {
                        code,
                        detail: detail.as_deref(),
                        message: message.as_deref(),
                    };
                    return self.a_signed_call_was_refused(key, code, end, is_so && !was_void);
                }
                match answer {
                    Ok(answer) if answer.text("outcome").as_deref() == Some("declined") => {
                        change.way = Way::Plain;
                        self.sharings.remove(key);
                        self.is_over(key, ChangeState::NotVerified);
                    }
                    Ok(answer) => match signed.is_confirmed(&answer) {
                        Some((rule, was_there)) => self.is_accepted(key, rule, was_there),
                        None => {
                            let what = "the answer isn't about the signed permission";
                            self.records(&key.computer, "rules.add", Unexpected::new(what));
                            self.nobody_knows(key, &identity);
                        }
                    },
                    Err(unexpected) => {
                        self.records(&key.computer, "rules.add", unexpected);
                        self.nobody_knows(key, &identity);
                    }
                }
            }
            End::Refused { code, .. } => {
                self.a_signed_call_was_refused(key, code, end, is_so && !was_void);
            }
        }
    }

    /// It counts on this computer. **Now it goes to the others, whoever looks:** the person has signed it for all of them.
    fn is_accepted(&mut self, key: &ConnectionKey, rule: Arc<str>, was_there: bool) {
        let id = self.next_number();
        let Some(change) = self.changes.get_mut(key) else {
            return;
        };
        let Way::Signed(signed) = std::mem::take(&mut change.way) else {
            return;
        };
        let said = Said::Done {
            rule: Some(rule),
            was_there,
        };
        change.phase = Phase::Reads(said, id);
        let passing = Passing {
            identity: change.identity.clone(),
            state: RuleSharing::Publishing,
            out: Some((id, signed.publish.ids)),
        };
        self.sharings.insert(key.clone(), passing);
        self.orders.push(Order::Publish(Publish {
            id: ChangeId(id),
            computer: key.computer.clone(),
            params: signed.publish.params,
            until: signed.deadline,
        }));
        self.reads_behind(key);
    }

    /// The bytes stay, for another "Add" of the person. The page goes on saying that nobody knows, whatever the list shows: only the word
    /// of Service Connections about exactly this permission lets it go to the other computers.
    fn nobody_knows(&mut self, key: &ConnectionKey, identity: &Arc<Identity>) {
        if let Some(change) = self.changes.get_mut(key)
            && let Way::Signed(signed) = &mut change.way
        {
            signed.is_uncertain = true;
        }
        if let Some(open) = &mut self.open {
            open.turn += 1;
        }
        self.is_over(key, ChangeState::NotKnown);
        self.says(key, identity, RuleSharing::AddNotKnown);
        self.reads_behind(key);
    }

    fn a_signed_call_was_refused(
        &mut self,
        key: &ConnectionKey,
        code: &str,
        end: End<'_>,
        is_so: bool,
    ) {
        let now = self.now;
        let here = self.here.get(&key.computer);
        let Some(change) = self.changes.get_mut(key) else {
            return;
        };
        let Way::Signed(signed) = &mut change.way else {
            return;
        };
        let is_retryable = LATER.contains(&code)
            && matches!(end, End::Refused { detail: Some(detail), .. }
                if Members::of_answer(detail).is_ok_and(|its| its.flag("retryable") == Some(true)));
        if is_retryable {
            // Service Connections has done nothing, so the same bytes are no second yes.
            let pause = PAUSES.get(signed.tries).copied();
            if let Some(pause) = pause.filter(|_| is_so && signed.may_go_again(here, now)) {
                signed.tries += 1;
                change.phase = Phase::Waits;
                return self.orders.push(Order::Wait(pause));
            }
        }
        if code == GRANT_CHANGED && is_so {
            change.way = Way::Asks {
                has_changed: true,
                session: None,
            };
            self.sharings.remove(key);
            return self.looks_once_more(key);
        }
        let was_uncertain = signed.is_uncertain;
        if !(was_uncertain && is_retryable) {
            change.way = Way::Plain;
        }
        match was_uncertain && code != GRANT_CHANGED {
            // The no is about this try. What became of the one before, nobody knows any better.
            true => self.passes(key, RuleSharing::AddNotKnown),
            false => {
                self.sharings.remove(key);
            }
        }
        self.is_refused(key, end);
    }

    pub(crate) fn published(&mut self, id: ChangeId, end: End<'_>) {
        let is_it = |passing: &&mut Passing| passing.out.as_ref().is_some_and(|out| out.0 == id.0);
        let Some(passing) = self.sharings.values_mut().find(is_it) else {
            return;
        };
        let Some((_, ids)) = passing.out.take() else {
            return;
        };
        passing.state = became(end, &ids);
    }

    /// The connection is left. What is still on its way goes on, and what became of it is told when it opens again.
    pub(crate) fn forgets_what_was_shared(&mut self, key: &ConnectionKey) {
        if !self.is_publishing(key) {
            self.sharings.remove(key);
        }
    }
}

/// What was prepared.
enum Read {
    /// `Some` when the computer wants it said, and from which moment on it's otherwise.
    OnlyHere(Option<Option<Millis>>),
    Shared(Box<Reviewed>),
}

/// A refusal's code, its detail as JSON, and its message.
type RefusalInside = (String, Option<Vec<u8>>, Option<String>);

/// The refusal that a service has put into its answer, as `{"error": {"code": …}}`.
fn refusal_inside(body: &[u8]) -> Option<RefusalInside> {
    let answer = Members::of_answer(body).ok()?;
    let error = answer.object("error")?;
    let detail = error.raw("detail").map(|raw| raw.as_bytes().to_vec());
    Some((error.text("code")?, detail, error.text("message")))
}

/// What the answer to `fleet.record_publish` says about these records. It names each that the computer has taken.
fn became(end: End<'_>, ids: &[String]) -> RuleSharing {
    let refused = |word: &str| match word {
        // The computer has passed it on to its service, and nobody has answered in time.
        "module_timeout" => RuleSharing::PublishNotKnown,
        other => RuleSharing::NotPublished { code: code(other) },
    };
    let body = match end {
        End::NotSent => return RuleSharing::PublishNotSent,
        End::NotKnown => return RuleSharing::PublishNotKnown,
        End::Refused { code, .. } => return refused(code),
        End::Answer(body) => body,
    };
    if let Some((code, ..)) = refusal_inside(body) {
        return refused(&code);
    }
    let taken = || {
        let answer = Members::of_answer(body).ok()?;
        if let Some(word) = answer.text("outcome") {
            return Some(refused(&word));
        }
        let records = answer.list("records")?;
        let named = records.into_iter().map(|raw| Members::of(raw)?.text("id"));
        let named: Option<Vec<String>> = named.collect();
        (named? == ids).then_some(RuleSharing::Published)
    };
    taken().unwrap_or(RuleSharing::PublishNotKnown)
}
