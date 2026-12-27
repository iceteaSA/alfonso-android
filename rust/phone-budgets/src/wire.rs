//! Reading what a Spending Tracker sends. Nothing is decided here but what can be read at all.
//!
//! **A status is taken whole or not at all.** If one Fonso's sums were left out because they can't be read, the page would hide
//! spending without a word. Only what stands beside the sums is read one by one: the rules for generated media, the keys that
//! nobody counts, and what another computer has set differently.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    sync::Arc,
};

use phone_merge::Millis;
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::limits;

/// Why an answer can't be read.
///
/// Its text names members and positions and never quotes the answer, so it can go to a log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unexpected(String);

impl fmt::Display for Unexpected {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "not an answer about spending: {}", self.0)
    }
}

impl std::error::Error for Unexpected {}

fn unexpected(error: &serde_json::Error) -> Unexpected {
    // The error's own text can quote a value.
    let (line, column) = (error.line(), error.column());
    let kind = error.classify();
    Unexpected(format!("{kind:?} error at line {line}, column {column}"))
}

/// The body of an answer. It may be bare or stand inside `{"result": ...}`.
fn body(bytes: &[u8]) -> Result<&RawValue, Unexpected> {
    #[derive(Deserialize)]
    struct Envelope<'a> {
        #[serde(borrow)]
        result: &'a RawValue,
    }
    if bytes.len() > limits::ANSWER {
        return Err(Unexpected(format!("{} bytes long", bytes.len())));
    }
    if let Ok(envelope) = serde_json::from_slice::<Envelope<'_>>(bytes) {
        return Ok(envelope.result);
    }
    serde_json::from_slice(bytes).map_err(|error| unexpected(&error))
}

fn read<'a, T: Deserialize<'a>>(raw: &'a RawValue) -> Result<T, Unexpected> {
    serde_json::from_str(raw.get()).map_err(|error| unexpected(&error))
}

/// One amount as it's sent: in three parts, in billionths of a dollar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub(crate) struct Spend {
    #[serde(rename = "priced_nanos")]
    pub priced: u64,
    #[serde(rename = "held_nanos")]
    pub held: u64,
    #[serde(rename = "estimated_nanos")]
    pub estimated: u64,
}

impl Spend {
    /// The amount. No reply says it as one number, so this is the only sum that the phone makes: of the parts of one amount.
    pub(crate) fn whole(self) -> u128 {
        u128::from(self.priced) + u128::from(self.held) + u128::from(self.estimated)
    }
}

#[derive(Debug, PartialEq, Deserialize)]
pub(crate) struct Period {
    #[serde(rename = "priced_nanos")]
    priced: u64,
    #[serde(rename = "held_nanos")]
    held: u64,
    #[serde(rename = "estimated_nanos")]
    estimated: u64,
    #[serde(rename = "limit_nanos")]
    pub limit: Option<u64>,
    source: Option<String>,
}

impl Period {
    pub(crate) fn spend(&self) -> Spend {
        Spend {
            priced: self.priced,
            held: self.held,
            estimated: self.estimated,
        }
    }

    /// The limit was set for this Fonso, and isn't the one for every Fonso.
    pub(crate) fn is_its_own(&self) -> bool {
        self.source.as_deref() == Some("override")
    }
}

/// What was spent for one thing, today and this month.
#[derive(Debug, PartialEq, Deserialize)]
pub(crate) struct Sums {
    pub day: Period,
    pub month: Period,
}

impl Sums {
    pub(crate) fn has_a_limit(&self) -> bool {
        self.day.limit.is_some() || self.month.limit.is_some()
    }
}

/// The limits for a Fonso without its own.
#[derive(Debug, PartialEq, Deserialize)]
pub(crate) struct Defaults {
    #[serde(rename = "day_nanos")]
    pub day: Option<u64>,
    #[serde(rename = "month_nanos")]
    pub month: Option<u64>,
}

/// What the status says about one computer.
#[derive(Debug, PartialEq)]
pub(crate) struct Report {
    pub machine: Arc<str>,
    pub name: Option<String>,
    /// It's the computer that sent the status.
    pub itself: bool,
    pub written_at: Option<Millis>,
    pub is_stale: bool,
    pub limits_match: bool,
    pub differs: Vec<Differs>,
}

/// One thing that is set differently on another computer.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct Differs {
    pub what: String,
    pub here: Option<String>,
    pub there: Option<String>,
}

pub(crate) type Shares = BTreeMap<Arc<str>, Spend>;

/// A key whose calls no limit counts.
#[derive(Debug, PartialEq, Deserialize)]
pub(crate) struct Uncounted {
    pub credential_id: String,
    #[serde(rename = "calls_this_month")]
    pub calls: u64,
}

/// The answer to `spend.limits.status`.
#[derive(Debug, PartialEq)]
pub(crate) struct Status {
    pub time_zone: String,
    pub at_limit: String,
    pub when_unreachable: Option<String>,
    pub synced_at: Option<Millis>,
    pub revision: u64,
    pub reports: Vec<Report>,
    pub overall: Sums,
    /// The parts of the overall amounts, by the ids of the computers.
    pub day_shares: Shares,
    pub month_shares: Shares,
    pub defaults: Defaults,
    pub fonsos: BTreeMap<Arc<str>, Sums>,
    pub projects: BTreeMap<Arc<str>, Sums>,
    pub sign_ins: BTreeMap<Arc<str>, Sums>,
    pub not_priced: u64,
    /// `None` if the Tracker is too old to know of such rules.
    pub media: Option<Rules>,
    pub uncounted: Vec<Uncounted>,
}

pub(crate) fn status(bytes: &[u8]) -> Result<Status, Unexpected> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        time_zone: String,
        at_limit: String,
        when_unreachable: Option<String>,
        synced_at_ms: Option<Millis>,
        #[serde(borrow)]
        computers: Option<Vec<ReportWire<'a>>>,
        #[serde(borrow)]
        overall: &'a RawValue,
        alfonso_default: Defaults,
        alfonso: BTreeMap<Arc<str>, Sums>,
        project: BTreeMap<Arc<str>, Sums>,
        sign_in: BTreeMap<Arc<str>, Sums>,
        unresolved_unmatched_metered_calls: u64,
        status_revision: u64,
        #[serde(borrow)]
        media: Option<&'a RawValue>,
        #[serde(borrow)]
        unknown_payer: Option<&'a RawValue>,
    }
    #[derive(Deserialize)]
    struct ReportWire<'a> {
        computer: Arc<str>,
        name: Option<String>,
        this: bool,
        written_at_ms: Option<Millis>,
        stale: bool,
        limits_match: bool,
        #[serde(borrow)]
        differs: Option<&'a RawValue>,
    }
    #[derive(Deserialize)]
    struct Overall {
        day: Part,
        month: Part,
    }
    #[derive(Deserialize)]
    struct Part {
        by_computer: Option<Shares>,
    }

    let wire: Wire<'_> = read(body(bytes)?)?;
    let shares: Overall = read(wire.overall)?;
    let mut machines = BTreeSet::new();
    let mut reports = Vec::new();
    for report in wire.computers.unwrap_or_default() {
        if !machines.insert(report.computer.clone()) {
            // Nobody can say which of the two counts.
            return Err(Unexpected("a computer is there twice".into()));
        }
        reports.push(Report {
            machine: report.computer,
            name: report.name,
            itself: report.this,
            written_at: report.written_at_ms,
            is_stale: report.stale,
            limits_match: report.limits_match,
            differs: each(report.differs).0,
        });
    }
    Ok(Status {
        time_zone: wire.time_zone,
        at_limit: wire.at_limit,
        when_unreachable: wire.when_unreachable,
        synced_at: wire.synced_at_ms,
        revision: wire.status_revision,
        reports,
        overall: read(wire.overall)?,
        day_shares: shares.day.by_computer.unwrap_or_default(),
        month_shares: shares.month.by_computer.unwrap_or_default(),
        defaults: wire.alfonso_default,
        fonsos: wire.alfonso,
        projects: wire.project,
        sign_ins: wire.sign_in,
        not_priced: wire.unresolved_unmatched_metered_calls,
        media: wire.media.map(rules),
        uncounted: each(wire.unknown_payer).0,
    })
}

/// The entries that can be read, and how many can't. `None` in place of the number if it's no list at all.
fn each<'a, T: Deserialize<'a>>(raw: Option<&'a RawValue>) -> (Vec<T>, Option<u32>) {
    let Some(raw) = raw else {
        return (Vec::new(), Some(0));
    };
    let Ok(sent) = serde_json::from_str::<Vec<&RawValue>>(raw.get()) else {
        return (Vec::new(), None);
    };
    let read: Vec<T> = (sent.iter())
        .filter_map(|one| serde_json::from_str(one.get()).ok())
        .collect();
    let lost = u32::try_from(sent.len() - read.len()).unwrap_or(u32::MAX);
    (read, Some(lost))
}

/// The rules for generated media of one computer.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Rules {
    pub rules: Vec<Rule>,
    /// How many can't be read.
    pub unreadable: u32,
    /// It's no list at all.
    pub is_unreadable: bool,
}

fn rules(raw: &RawValue) -> Rules {
    let (rules, unreadable) = each(Some(raw));
    Rules {
        rules,
        unreadable: unreadable.unwrap_or(0),
        is_unreadable: unreadable.is_none(),
    }
}

/// One rule for generated media, or, in the check of one Fonso, a limit that applies to it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct Rule {
    pub rule_id: Option<Arc<str>>,
    pub scope: String,
    pub id: Option<Arc<str>>,
    pub covers: String,
    pub mode: String,
    pub period: Option<String>,
    #[serde(rename = "limit_nanos")]
    pub limit: Option<u64>,
    #[serde(rename = "spent_nanos")]
    pub spent: Option<u64>,
    /// Only in the check.
    #[serde(rename = "remaining_nanos")]
    pub remaining: Option<u64>,
    #[serde(rename = "resets_at_ms")]
    pub ends_at: Option<Millis>,
    #[serde(rename = "since_ms")]
    pub since: Option<Millis>,
    #[serde(default, rename = "by_computer")]
    pub breakdown: Breakdown,
}

/// Whether what was spent under a rule is told by computer. Only then the computers count together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Breakdown {
    /// There is none, or nobody stands in it.
    #[default]
    None,
    Some,
    /// A broken one says nothing about how is counted. It mustn't hide the rule.
    Unreadable,
}

impl<'de> Deserialize<'de> for Breakdown {
    fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let raw = <&RawValue>::deserialize(from)?;
        Ok(match serde_json::from_str::<Option<Shares>>(raw.get()) {
            Err(_) => Self::Unreadable,
            Ok(None) => Self::None,
            Ok(Some(shares)) if shares.is_empty() => Self::None,
            Ok(Some(_)) => Self::Some,
        })
    }
}

/// The answer to `spend.limits.media_check`.
#[derive(Debug, PartialEq)]
pub(crate) struct Checked {
    /// By the kind of media. `None` for one that can't be read.
    pub kinds: BTreeMap<String, Option<Decision>>,
    /// The workspace of the project that was asked about.
    pub workspace: Option<Arc<str>>,
}

/// Which rule decides about one kind of media.
#[derive(Debug, PartialEq)]
pub(crate) struct Decision {
    pub mode: String,
    pub rule_id: Option<Arc<str>>,
    pub is_default: bool,
    pub limits: Vec<Rule>,
    /// How many of the limits can't be read.
    pub unreadable: u32,
}

pub(crate) fn checked(bytes: &[u8]) -> Result<Checked, Unexpected> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(borrow)]
        media: BTreeMap<String, &'a RawValue>,
        workspace_id: Option<Arc<str>>,
    }
    #[derive(Deserialize)]
    struct DecisionWire<'a> {
        mode: String,
        rule_id: Option<Arc<str>>,
        default: Option<bool>,
        #[serde(borrow)]
        limits: Option<&'a RawValue>,
    }
    let wire: Wire<'_> = read(body(bytes)?)?;
    let decision = |raw: &RawValue| {
        let wire: DecisionWire<'_> = serde_json::from_str(raw.get()).ok()?;
        let (limits, unreadable) = each(wire.limits);
        Some(Decision {
            mode: wire.mode,
            rule_id: wire.rule_id,
            is_default: wire.default == Some(true),
            limits,
            unreadable: unreadable?,
        })
    };
    Ok(Checked {
        kinds: (wire.media.into_iter())
            .map(|(kind, raw)| (kind, decision(raw)))
            .collect(),
        workspace: wire.workspace_id,
    })
}

/// One time that a limit was reached.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct Happened {
    #[serde(rename = "at_ms")]
    pub at: Millis,
    pub cursor: Arc<str>,
    pub decision: String,
    pub limit: HappenedLimit,
    #[serde(rename = "card_id")]
    pub card: Option<Arc<str>>,
    #[serde(rename = "agent_id")]
    pub fonso: Option<Arc<str>>,
    #[serde(rename = "project_id")]
    pub project: Option<Arc<str>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct HappenedLimit {
    pub scope: String,
    pub id: Option<Arc<str>>,
    pub period: String,
    #[serde(rename = "limit_nanos")]
    pub nanos: u64,
}

/// One page of the answer to `spend.limits.events`, the oldest first.
#[derive(Debug, PartialEq)]
pub(crate) struct Events {
    /// Those that can be read.
    pub rows: Vec<Happened>,
    /// How many there are, also those that can't be read.
    pub count: usize,
    /// Where the page ends. `None` for an empty page.
    pub last: Option<Arc<str>>,
    /// The newest event that there is, on whichever page.
    pub through: Arc<str>,
}

pub(crate) fn events(bytes: &[u8]) -> Result<Events, Unexpected> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        #[serde(borrow)]
        rows: Vec<&'a RawValue>,
        through: Arc<str>,
    }
    #[derive(Deserialize)]
    struct Place {
        cursor: Arc<str>,
    }
    let wire: Wire<'_> = read(body(bytes)?)?;
    // An event that can't be read has a place as well. Without it, a page of such events would come again for ever.
    let place = |raw: &&RawValue| serde_json::from_str::<Place>(raw.get()).ok();
    let last = (wire.rows.iter().rev()).find_map(place);
    Ok(Events {
        rows: (wire.rows.iter())
            .filter_map(|raw| serde_json::from_str(raw.get()).ok())
            .collect(),
        count: wire.rows.len(),
        last: last.map(|place| place.cursor),
        through: wire.through,
    })
}

/// The revision in a notice of `spend.limits.subscribe`. `None` if it can't be read, and then anything may have changed.
pub(crate) fn notice(bytes: &[u8]) -> Option<u64> {
    #[derive(Deserialize)]
    struct Wire {
        status_revision: u64,
    }
    let wire: Wire = read(body(bytes).ok()?).ok()?;
    Some(wire.status_revision)
}
