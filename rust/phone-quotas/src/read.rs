//! One answer to `usage.get`: every account that a computer reads, with its numbers as the computer has reported them.
//!
//! An account of which anything can't be read is left out as a whole and counted. With only a part of its limits it could look as if
//! there were more left than there is.

use std::collections::HashSet;
use std::sync::Arc;

use phone_merge::Millis;
use phone_wire::read_moment;
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::limits;
use crate::names;
use crate::rows::{
    AccountKey, Amount, Charge, CreditPool, Funding, Limit, LimitName, ResetKind, ResetUse, Tone,
    UnmeteredPool, WhyNoReading, WhyStale,
};

/// What one answer says.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Reading {
    /// In the order of the computer.
    pub entries: Vec<Arc<Entry>>,
    /// When the computer uses saved resets by itself, by provider.
    pub uses: Vec<(String, ResetUse)>,
    /// How many accounts can't be read.
    pub unreadable: u32,
    /// The providers of which these are surely all accounts. Of any other one, an account that isn't here may still be signed in: the
    /// computer couldn't look, for example because its vault hasn't answered yet.
    pub complete: HashSet<String>,
    /// Those of the entries that this answer doesn't have, from an earlier one. See [`Lane::has_read`](crate::lane::Lane::has_read).
    pub kept: HashSet<AccountKey>,
}

/// One account on one computer.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Entry {
    pub provider: Arc<str>,
    pub account: Option<Arc<str>>,
    pub person: Option<Arc<str>>,
    /// The sign-in on this computer. It says nothing about the same account on another one.
    pub sign_in: Option<Arc<str>>,
    /// The same on every computer that holds this key. Only for a stored key of which nobody can say whose account it is.
    pub same_key: Option<Arc<str>>,
    /// What the person has called the key on this computer.
    pub label: Option<Arc<str>>,
    pub name: Option<Arc<str>>,
    pub organisation: Option<Arc<str>>,
    pub plan: Option<Arc<str>>,
    /// When the provider was read last with success.
    pub fetched_at: Option<Millis>,
    pub source: Option<Arc<str>>,
    pub read_lasting: Option<Millis>,
    /// The sign-in works, also if there is no limit.
    pub is_connected: bool,
    pub limits: Vec<HeldLimit>,
    pub unmetered: Vec<UnmeteredPool>,
    pub credit: Vec<CreditPool>,
    pub saved: Option<Saved>,
    pub stale: Option<Stale>,
    pub error: Option<WhyNoReading>,
    pub reasons: Option<phone_causes::Reasons>,
    pub message: Option<Arc<str>>,
}

/// A limit, and with which ones of other accounts it's added up.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HeldLimit {
    pub limit: Limit,
    pub sum: Sum,
}

/// Limits of several accounts are one sum if this is the same.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Sum {
    /// The provider's own name for a limit.
    Named(Arc<str>),
    /// So many minutes long.
    Minutes(i64),
    /// The first, second or third one, if its length isn't known.
    Slot(&'static str),
}

/// The saved resets of an account.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Saved {
    pub available: u32,
    /// The soonest first.
    pub expiries: Vec<Millis>,
    pub kinds: Vec<SavedKind>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SavedKind {
    pub kind: ResetKind,
    pub available: u32,
    pub expires_at: Option<Millis>,
}

/// The numbers couldn't be read anew.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Stale {
    pub since: Option<Millis>,
    pub why: Option<WhyStale>,
}

/// Anything else would join two keys for a mistake of somebody.
fn is_id_of_a_key(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

impl Entry {
    /// A stored key of which nobody can say whose account it is. Older computers don't give it an id.
    pub fn is_key(&self) -> bool {
        let is_stored = || {
            self.sign_in
                .as_ref()
                .is_some_and(|name| name.starts_with("apikey:"))
        };
        self.account.is_none() && (self.same_key.is_some() || is_stored())
    }

    /// A person who has never signed in there, or whose plan has no limits, has nothing to see.
    pub fn is_hidden(&self) -> bool {
        matches!(
            self.error,
            Some(WhyNoReading::NoSignIn | WhyNoReading::NoQuota)
        )
    }

    /// Its last reading has worked.
    pub fn is_sound(&self) -> bool {
        self.stale.is_none() && self.error.is_none()
    }

    pub fn has_numbers(&self) -> bool {
        !(self.limits.is_empty() && self.unmetered.is_empty() && self.credit.is_empty())
    }

    /// The worst of its limits. Nobody knows it without one.
    pub fn tone(&self) -> Tone {
        let tones = self.limits.iter().map(|held| held.limit.tone);
        tones
            .max_by_key(|tone| tone.urgency())
            .unwrap_or(Tone::Unknown)
    }
}

/// `None` if it's no such answer.
pub(crate) fn read(bytes: &[u8]) -> Option<Reading> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Whole<'a> {
        #[serde(borrow)]
        result: &'a RawValue,
        #[serde(borrow, default)]
        saved_reset_use: Option<&'a RawValue>,
        #[serde(borrow, default)]
        complete_providers: Option<&'a RawValue>,
    }
    if bytes.len() > limits::ANSWER {
        return None;
    }
    let mut raw: &RawValue = serde_json::from_slice(bytes).ok()?;
    let (mut uses, mut complete) = (None, None);
    // The answer can stand inside a `result` of its own, and the list inside another one.
    for _ in 0..2 {
        if raw.get().starts_with('{') {
            let whole: Whole<'_> = serde_json::from_str(raw.get()).ok()?;
            raw = whole.result;
            uses = uses.or(whole.saved_reset_use);
            complete = complete.or(whole.complete_providers);
        }
    }
    let list: Vec<&RawValue> = serde_json::from_str(raw.get()).ok()?;
    let mut reading = Reading {
        uses: uses.map(read_uses).unwrap_or_default(),
        // Whatever isn't a list of names allows nobody to leave an account out.
        complete: (complete.and_then(|raw| serde_json::from_str(raw.get()).ok()))
            .unwrap_or_default(),
        ..Reading::default()
    };
    for (at, raw) in list.into_iter().enumerate() {
        let entry = serde_json::from_str::<Wire>(raw.get()).ok();
        match entry.filter(|_| at < limits::ACCOUNTS) {
            Some(entry) => reading.entries.push(Arc::new(entry.into())),
            None => reading.unreadable += 1,
        }
    }
    Some(reading)
}

fn read_uses(raw: &RawValue) -> Vec<(String, ResetUse)> {
    let uses: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(raw.get()).unwrap_or_default();
    let read = |word: &serde_json::Value| match word.as_str() {
        Some("before_expiry") => ResetUse::BeforeExpiry,
        Some("when_work_stops") => ResetUse::WhenWorkStops,
        // Usage Limits' own rule for a word that isn't known.
        _ => ResetUse::ByHand,
    };
    let uses = uses.iter();
    uses.map(|(provider, word)| (provider.clone(), read(word)))
        .collect()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Wire {
    provider: Arc<str>,
    account: Option<Arc<str>>,
    person_id: Option<Arc<str>>,
    credential_ref: Option<Arc<str>>,
    same_key: Option<Arc<str>>,
    label: Option<Arc<str>>,
    account_info: Option<Info>,
    fetched_at: Option<String>,
    source: Option<Arc<str>>,
    usage: Option<Usage>,
    spend: Option<Vec<Pool>>,
    saved_resets: Option<Resets>,
    stale: Option<Old>,
    error_class: Option<String>,
    error: Option<String>,
    causes: Option<serde_json::Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Info {
    email: Option<String>,
    org_name: Option<String>,
    plan_type: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Usage {
    primary: Option<Window>,
    secondary: Option<Window>,
    tertiary: Option<Window>,
    extra_rate_windows: Option<Vec<Extra>>,
    unmetered_pools: Option<Vec<Unmetered>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Window {
    raw_used_percent: Option<f64>,
    used_percent: Option<f64>,
    resets_at: Option<String>,
    window_minutes: Option<i64>,
    window_kind: Option<String>,
}

#[derive(Deserialize)]
struct Extra {
    id: String,
    title: Option<String>,
    window: Window,
}

#[derive(Deserialize)]
struct Unmetered {
    id: Arc<str>,
    title: Option<String>,
    charge: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pool {
    id: Arc<str>,
    label: Option<Arc<str>>,
    funding: Option<String>,
    remaining: Option<Sent>,
    total: Option<Sent>,
    expires_at: Option<String>,
    resets_at: Option<String>,
}

#[derive(Deserialize)]
struct Sent {
    minor: i64,
    exponent: i32,
    unit: Arc<str>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Resets {
    available_count: Option<i64>,
    credits: Option<Vec<Credit>>,
    kinds: Option<Vec<OneKind>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Credit {
    expires_at: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OneKind {
    kind: String,
    available_count: i64,
    soonest_expires_at: Option<String>,
}

#[derive(Deserialize)]
struct Old {
    since: Option<String>,
    class: Option<String>,
}

fn moment(text: Option<String>) -> Option<Millis> {
    text.as_deref().and_then(read_moment)
}

fn count(count: i64) -> u32 {
    u32::try_from(count.max(0)).unwrap_or(u32::MAX)
}

impl From<Wire> for Entry {
    fn from(wire: Wire) -> Self {
        let info = wire.account_info.unwrap_or(Info {
            email: None,
            org_name: None,
            plan_type: None,
        });
        // An id that is there and empty is none. Two of those would be one account otherwise.
        let account = wire.account.filter(|id| !id.trim().is_empty());
        let name = names::of_account(
            info.email.as_deref(),
            info.org_name.as_deref(),
            account.as_deref(),
        );
        let organisation = info.org_name.as_deref().and_then(names::text);
        let plan = info.plan_type.as_deref().and_then(names::text);
        let is_connected = wire.usage.is_some();
        let error = wire.error_class.map(WhyNoReading::of);
        // With a sign-in, this text is one for the log. Whoever has nothing to see still isn't on the page.
        let has_no_sign_in = account.is_none() && wire.credential_ref.is_none();
        let has_nothing = matches!(error, Some(WhyNoReading::NoSignIn | WhyNoReading::NoQuota));
        let says = wire
            .error
            .as_deref()
            .filter(|_| has_no_sign_in && !has_nothing && !is_connected);
        let says = says.and_then(names::text);
        let says = says.map(|says| WhyNoReading::Says(names::cut(says, limits::EXPLAINED)));
        let reasons = wire.causes.and_then(|causes| {
            phone_causes::Reasons::in_value(&serde_json::json!({"causes": causes}))
        });
        let (limits, unmetered) = wire.usage.map(Usage::into_parts).unwrap_or_default();
        let label = wire.label.as_deref().and_then(names::text);
        Self {
            provider: wire.provider,
            same_key: (wire.same_key).filter(|key| account.is_none() && is_id_of_a_key(key)),
            label: label.map(|label| names::cut(label, limits::LABEL)),
            account,
            person: wire.person_id.filter(|id| !id.trim().is_empty()),
            sign_in: wire.credential_ref,
            name: name.map(Into::into),
            organisation: organisation.map(Into::into),
            plan: plan.map(|plan| names::of_plan(plan).into()),
            source: wire.source,
            read_lasting: None,
            fetched_at: moment(wire.fetched_at),
            is_connected,
            limits,
            unmetered,
            credit: (wire.spend.into_iter().flatten()).map(Into::into).collect(),
            saved: wire.saved_resets.map(Into::into),
            stale: wire.stale.map(|stale| Stale {
                since: moment(stale.since),
                why: stale.class.map(WhyStale::of),
            }),
            error: says.or(error),
            message: reasons.as_ref().and(wire.error.map(Into::into)),
            reasons,
        }
    }
}

impl Usage {
    fn into_parts(self) -> (Vec<HeldLimit>, Vec<UnmeteredPool>) {
        let slots = [
            ("primary", self.primary),
            ("secondary", self.secondary),
            ("tertiary", self.tertiary),
        ];
        let slots = slots.into_iter().filter_map(|(slot, window)| {
            let window = window?;
            let sum = match window.window_minutes {
                Some(minutes) if minutes > 0 => Sum::Minutes(minutes),
                _ => Sum::Slot(slot),
            };
            window.held(slot.into(), None, sum)
        });
        let named = (self.extra_rate_windows.into_iter().flatten()).filter_map(|extra| {
            let title = extra.title.unwrap_or_else(|| extra.id.clone());
            let sum = Sum::Named(title.as_str().into());
            let id = format!("extra:{}", extra.id).into();
            extra.window.held(id, names::text(&title), sum)
        });
        let unmetered = self.unmetered_pools.into_iter().flatten();
        let unmetered = unmetered.map(|pool| UnmeteredPool {
            id: pool.id,
            title: pool.title.as_deref().and_then(names::text).map(Into::into),
            charge: match pool.charge.as_str() {
                "included" => Charge::Included,
                // Also a word that isn't known: a person who expects to pay loses less than one who doesn't.
                _ => Charge::PayAsYouGo,
            },
        });
        (slots.chain(named).collect(), unmetered.collect())
    }
}

impl Window {
    /// `None` without a number: nobody has measured it.
    fn held(self, id: Arc<str>, title: Option<&str>, sum: Sum) -> Option<HeldLimit> {
        let used_percent = self.raw_used_percent.or(self.used_percent)?;
        let limit = Limit {
            id,
            name: LimitName::of(title, self.window_kind.as_deref(), self.window_minutes),
            used_percent,
            tone: Tone::of(used_percent),
            resets_at: moment(self.resets_at),
        };
        Some(HeldLimit { limit, sum })
    }
}

impl From<Sent> for Amount {
    fn from(sent: Sent) -> Self {
        let Sent {
            minor,
            exponent,
            unit,
        } = sent;
        Self {
            minor,
            exponent,
            unit,
        }
    }
}

impl From<Pool> for CreditPool {
    fn from(pool: Pool) -> Self {
        let remaining: Option<Amount> = pool.remaining.map(Into::into);
        let total: Option<Amount> = pool.total.map(Into::into);
        let used = remaining.as_ref().zip(total.as_ref());
        let used = used.filter(|(_, total)| total.minor > 0);
        Self {
            label: pool.label.unwrap_or_else(|| pool.id.clone()),
            id: pool.id,
            funding: match pool.funding.as_deref() {
                Some("subscription") => Some(Funding::Plan),
                Some("purchased") => Some(Funding::Bought),
                Some("granted") => Some(Funding::Granted),
                _ => None,
            },
            used: used.map(|(left, total)| (1.0 - left.value() / total.value()).clamp(0.0, 1.0)),
            is_empty: remaining.as_ref().is_some_and(|left| left.minor <= 0),
            remaining,
            total,
            expires_at: moment(pool.expires_at),
            resets_at: moment(pool.resets_at),
        }
    }
}

impl From<Resets> for Saved {
    fn from(resets: Resets) -> Self {
        let credits = resets.credits.into_iter().flatten();
        let mut expiries: Vec<_> = credits
            .filter_map(|credit| moment(credit.expires_at))
            .collect();
        expiries.sort_unstable();
        let kinds = resets.kinds.into_iter().flatten().map(|kind| SavedKind {
            kind: ResetKind::of(&kind.kind),
            available: count(kind.available_count),
            expires_at: moment(kind.soonest_expires_at),
        });
        let mut kinds: Vec<_> = kinds.collect();
        kinds.sort_by(|one, other| one.kind.cmp(&other.kind));
        Self {
            available: count(resets.available_count.unwrap_or(0)),
            expiries,
            kinds,
        }
    }
}
