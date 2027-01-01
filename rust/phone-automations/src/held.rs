//! One automation as its computer sent it, read once. Everything that no other row and no tap can change is decided here.

use std::sync::Arc;

use automation_review::Row;
use phone_causes::Reasons;
use phone_merge::{FonsoId, Millis};
use serde_json::{Value, value::RawValue};

use crate::{
    json::{Member, Members},
    limits,
    moments::{Cron, Days, is_moment, read_cron, read_interval, read_moment},
    rows::{
        Decline, Fires, FiresOn, Hold, KeptBy, KeyNeeded, LastRun, Maker, Name, NamePart, Offer,
        Outcome, PersonaName, Reaches, TheirWords, Update,
    },
    words::{is_code, is_written, readable},
};

/// An automation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Held {
    pub id: Arc<str>,
    pub state: State,
    pub off: Off,
    pub off_reasons: Option<Reasons>,
    pub over: Option<Box<Over>>,
    /// The name that was made for this copy.
    pub name: Option<Name>,
    /// `None` also if it only repeats the id.
    pub title: Option<TheirWords>,
    pub purpose: Option<TheirWords>,
    /// The purpose in a few words. An older computer doesn't send it.
    pub summary: Option<TheirWords>,
    /// What several automations have in common. An older computer doesn't send it.
    pub kind: Option<Kind>,
    pub icon: Option<Arc<str>>,
    pub version: Option<i64>,
    pub owner: Option<FonsoId>,
    pub reaches: Reaches,
    pub last_run: Option<LastRun>,
    pub last_run_reasons: Option<Reasons>,
    pub fires: Fires,
    /// It runs once, at a fixed moment. `Some(None)` if that moment can't be read.
    pub once: Option<Option<Millis>>,
    /// When it runs, if it does so a single time. One that starts again and again has none, whatever its computer says about its next run.
    pub runs_once_at: Option<Millis>,
    pub ends_with_first_match: bool,
    pub ends_at: Option<Millis>,
    pub template: Option<Arc<str>>,
    pub persona: Option<Persona>,
    pub made_by: Option<Maker>,
    pub kept_by: Option<KeptBy>,
    /// All texts of its parameters, one on each line.
    pub said: Arc<str>,
    /// Those that somebody has written, for the card.
    pub words: Arc<[TheirWords]>,
    pub reminder_note: Option<ReminderNote>,
    /// It's only asked for, and the computer has nothing stored under its id.
    pub is_projected: bool,
    pub waits_for_key: bool,
    pub decline: Option<Decline>,
    pub update: Option<Update>,
    pub hold: Option<Hold>,
    pub keys: Arc<[KeyNeeded]>,
    /// What the computer says can be done. `None` for one of an older version, which doesn't say it.
    pub allowed: Option<Offer>,
    pub restore: Option<Row>,
}

/// What several automations are, such as "Reminders", in the words of whoever made it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Kind {
    pub id: Arc<str>,
    pub title: Option<TheirWords>,
    pub summary: Option<TheirWords>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Over {
    pub reasons: Option<Reasons>,
    pub says: Option<TheirWords>,
}

impl Over {
    fn read(row: &Members<'_>) -> Option<Box<Self>> {
        let reasons = row.reasons();
        let says = line(row, "over_reason", limits::TEXT);
        (reasons.is_some() || says.is_some()).then(|| Box::new(Self { reasons, says }))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReminderNote {
    /// Where the shortened note stands among the card's words, if it fit there at all.
    pub slot: Option<usize>,
    pub full: TheirWords,
}

/// Why an automation is [off](State::Disabled).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Off {
    /// A Resume request supersedes the earlier pause until the computer stops reporting it.
    Resume(Resume),
    /// It has moved here with its Fonso, and nobody has approved it here yet.
    Moved,
    /// The move has turned it off for another reason. The computer says why, and what helps.
    AfterMove { says: TheirWords },
    /// It has come to a computer that takes the place of another one, and waits for somebody to resume it there.
    Replaced,
    /// Its owner has paused it.
    ByOwner,
    /// The computer has turned it off by itself, for example because it ran too often.
    ByComputer,
    /// The person has paused it, or nobody says who did.
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Resume {
    Card,
    Key,
    /// The person has said no.
    Declined,
    /// It came to nothing without a word of the person.
    Ended,
}

fn resume(row: &Members<'_>) -> Option<(Off, Reasons)> {
    let causes: Value = row.read("causes")?;
    let status = match causes[0]["code"].as_str()? {
        "waiting_for_card" => Resume::Card,
        "waiting_for_key" => Resume::Key,
        "approval_declined" => Resume::Declined,
        "approval_expired" | "key_not_granted" => Resume::Ended,
        _ => return None,
    };
    Some((Off::Resume(status), Reasons::in_list(&causes)?))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Enabled,
    Disabled,
    NeedsReconciling,
    Pending,
    Removed,
    Other(Option<Arc<str>>),
}

/// The persona whose version an automation runs. It needn't come with it: see [`Held::comes_with`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Persona {
    pub name: PersonaName,
    pub package: Arc<str>,
    pub is_off: bool,
}

/// Why a row can't be shown.
pub(crate) struct Unreadable {
    /// Its id, if at least that can be read.
    pub id: Option<Arc<str>>,
}

pub(crate) fn read_row(raw: &RawValue) -> Result<Held, Unreadable> {
    let row = Members::of(raw).ok_or(Unreadable { id: None })?;
    let id = row.id("flow_id").ok_or(Unreadable { id: None })?;
    let mut held = read_members(&row, &id).ok_or(Unreadable { id: Some(id) })?;
    if row.has("restore") {
        let restore = Row::read(raw.get().as_bytes());
        held.restore = restore.restore_pending.then_some(restore);
    }
    Ok(held)
}

/// `None` only if nobody could say how it stands. Whatever else can't be read is missing or unknown on the card.
pub(crate) fn read_members(row: &Members<'_>, id: &Arc<str>) -> Option<Held> {
    let state = match row.text("state")?.as_str() {
        "" => return None,
        "enabled" => State::Enabled,
        "disabled" => State::Disabled,
        "needs_reconcile" => State::NeedsReconciling,
        "pending_approval" => State::Pending,
        "removed" => State::Removed,
        word => State::Other(is_code(word).then(|| word.into())),
    };
    let words = |member: &str, most| line(row, member, most);
    let owner = row.id("owner").map(|id| FonsoId::from(&*id));
    let persona = row.object("persona").and_then(|from| {
        Some(Persona {
            name: PersonaName {
                id: from.id("id")?,
                title: line(&from, "title", limits::NAME),
            },
            package: from.id("package")?,
            is_off: from.is_true("off"),
        })
    });
    let kept_by = match row.get("managed_by") {
        Member::Absent | Member::Null => None,
        _ => Some(kept_by(row).unwrap_or(KeptBy::Other)),
    };
    let decline = row
        .text("install_decline_reason")
        .map(|reason| read_decline(&reason));
    let waits_for_key = is(row, "waiting_on", "keys");
    let template = row.id("template");
    let (said, written, reminder_note) = params(row, template.as_deref() == Some("remind-at"));
    let (fires, once) = fires(row);
    let runs_once = (row.object("when")).is_some_and(|when| when.is_false("repeats"));
    let title = words("title", limits::NAME).filter(|title| *title.0 != **id);
    let (off, off_reasons) = if state == State::Disabled
        && let Some((why, causes)) = resume(row)
    {
        (why, Some(causes))
    } else {
        let why = off(row);
        let causes = off_reasons(row, &why);
        (why, causes)
    };
    let last_run = row.object("last_run");
    Some(Held {
        id: id.clone(),
        off_reasons,
        off,
        over: if state == State::Removed {
            Over::read(row)
        } else {
            None
        },
        name: row.object("name").and_then(|name| read_name(&name)),
        title,
        purpose: words("purpose", limits::TEXT),
        summary: words("summary", limits::TEXT),
        kind: row.object("kind").and_then(|kind| {
            Some(Kind {
                id: kind.id("id")?,
                title: line(&kind, "title", limits::NAME),
                summary: line(&kind, "summary", limits::TEXT),
            })
        }),
        icon: icon(row),
        version: row.number("version"),
        reaches: reaches(row, owner.as_ref()),
        owner,
        last_run: last_run.as_ref().and_then(|run| {
            Some(LastRun {
                at: run.number("at_ms").filter(|at| is_moment(*at))?,
                outcome: outcome(&run.text("outcome")?),
            })
        }),
        last_run_reasons: last_run.as_ref().and_then(Members::reasons),
        fires,
        once,
        runs_once_at: (moment(row, "next_run_at_ms").or(once.flatten())).filter(|_| runs_once),
        ends_with_first_match: is(row, "ends", "first_match"),
        ends_at: moment(row, "expires_at_ms"),
        template,
        persona,
        made_by: row.object("made_by").and_then(|by| maker(&by)),
        kept_by,
        said,
        words: written,
        reminder_note,
        is_projected: row.is_true("projected"),
        waits_for_key,
        decline,
        update: update(row, decline),
        hold: row.object("install_hold").map(|hold| Hold {
            waits_for_computer: is(&hold, "reason", "catalog_status_stale"),
            since: moment(&hold, "since_ms"),
        }),
        keys: keys(row, waits_for_key, decline),
        allowed: allowed(row),
        restore: None,
        state,
    })
}

impl Held {
    /// The persona that it belongs to.
    ///
    /// A copy that a Fonso has made of a template names a persona, too, as soon as its package has one. It's still the
    /// Fonso's own copy, and nobody puts it back.
    pub(crate) fn comes_with(&self) -> Option<&Persona> {
        let is_kept = matches!(self.kept_by, Some(KeptBy::Persona(_)));
        (self.persona.as_ref()).filter(|_| self.template.is_none() || is_kept)
    }

    /// An owner of a persona flow or template copy is not evidence of a separate installation.
    pub(crate) fn installer(&self) -> Option<&FonsoId> {
        if self.template.is_some() || self.comes_with().is_some() {
            return None;
        }
        self.owner.as_ref()
    }

    /// The Fonso whose face stands on the card.
    pub(crate) fn fonso(&self) -> Option<&FonsoId> {
        match &self.reaches {
            Reaches::Fonso(id) => Some(id),
            _ => None,
        }
    }

    /// The Fonso that it belongs to: the one that it wakes, and else the one that has it.
    pub(crate) fn belongs_to(&self) -> Option<&FonsoId> {
        self.fonso().or(self.owner.as_ref())
    }

    /// What an older computer would do, by the rule that the iPhone has for it.
    pub(crate) fn allowed_before(&self) -> Offer {
        let reaches_few = match self.reaches {
            Reaches::Fonso(_) | Reaches::EveryFonso => true,
            Reaches::Workspace { .. } | Reaches::Nobody | Reaches::Unknown => false,
        };
        let is_kept = self.kept_by.is_some() || self.comes_with().is_some();
        Offer {
            uninstall: reaches_few
                && !is_kept
                && !self.is_projected
                && self.state != State::Removed,
            ..Offer::default()
        }
    }
}

fn is(from: &Members<'_>, member: &str, word: &str) -> bool {
    from.text(member).as_deref() == Some(word)
}

pub(crate) fn line(from: &Members<'_>, member: &str, most: usize) -> Option<TheirWords> {
    readable(&from.text(member)?, most).map(|text| TheirWords(text.into()))
}

pub(crate) fn moment(from: &Members<'_>, member: &str) -> Option<Millis> {
    from.number(member).filter(|at| is_moment(*at))
}

/// The name of an icon, if it's of the kind that Lucide has.
pub(crate) fn icon(from: &Members<'_>) -> Option<Arc<str>> {
    let name = from.text("icon")?;
    let is_name = (1..=64).contains(&name.len())
        && (name.bytes()).all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    is_name.then(|| name.into())
}

pub(crate) fn outcome(word: &str) -> Outcome {
    match word {
        "succeeded" => Outcome::Succeeded,
        "failed" => Outcome::Failed,
        "cancelled" => Outcome::Cancelled,
        "needs_reconcile" => Outcome::NeedsReconciling,
        "pending" => Outcome::Pending,
        _ => Outcome::Other {
            word: is_code(word).then(|| word.into()),
        },
    }
}

pub(crate) fn read_decline(reason: &str) -> Decline {
    match reason {
        "keys_ended" => Decline::KeysRefused,
        "keys_deadline_elapsed" => Decline::KeysTooLate,
        _ => Decline::Other,
    }
}

/// This reason comes first: after a move an older computer names the owner, although no Fonso has paused anything.
fn off(row: &Members<'_>) -> Off {
    let Some(why) = row.object("disabled") else {
        return Off::Other;
    };
    if is(&why, "reason", "moved_pending_approval") {
        return Off::Moved;
    }
    match why.text("by").as_deref() {
        Some("move") => {
            line(&why, "reason", limits::TEXT).map_or(Off::Replaced, |says| Off::AfterMove { says })
        }
        Some("owner") => Off::ByOwner,
        // On a replacement computer, `operator` names who may resume the automation, not who paused it.
        Some("operator") if first_cause(&why).as_deref() == Some("computer_replaced") => {
            Off::Replaced
        }
        Some("operator" | "persona") | None => Off::Other,
        Some(_) => Off::ByComputer,
    }
}

fn first_cause(from: &Members<'_>) -> Option<String> {
    let causes: Value = from.read("causes")?;
    Some(causes[0]["code"].as_str()?.to_owned())
}

fn off_reasons(row: &Members<'_>, off: &Off) -> Option<Reasons> {
    let disabled = row.object("disabled")?;
    if matches!(off, Off::AfterMove { .. }) {
        return disabled.reasons();
    }
    let causes: Value = disabled.read("causes")?;
    let is_known = match off {
        Off::Replaced => causes[0]["code"] == "computer_replaced",
        // A pause of the person can have their own reason, which we must not replace.
        Off::ByComputer | Off::Other if !is_by_the_person(&disabled) => matches!(
            causes[0]["code"].as_str(),
            Some("rate_paused" | "permission_lost" | "approval_expired" | "agent_retired")
        ),
        _ => false,
    };
    is_known.then(|| Reasons::in_list(&causes)).flatten()
}

fn is_by_the_person(disabled: &Members<'_>) -> bool {
    matches!(disabled.text("by").as_deref(), Some("operator" | "persona"))
}

fn maker(by: &Members<'_>) -> Option<Maker> {
    match by.text("kind")?.as_str() {
        "operator" => Some(Maker::You),
        "agent" => Some(Maker::Fonso(FonsoId::from(&*by.id("agent_id")?))),
        _ => None,
    }
}

fn kept_by(row: &Members<'_>) -> Option<KeptBy> {
    let from = row.object("managed_by")?;
    match from.text("kind")?.as_str() {
        "persona" => Some(KeptBy::Persona(PersonaName {
            id: from.id("persona_id")?,
            title: line(&from, "title", limits::NAME),
        })),
        "module" => from.id("module").map(KeptBy::Module),
        _ => None,
    }
}

fn reaches(row: &Members<'_>, owner: Option<&FonsoId>) -> Reaches {
    let from = match row.get("audience") {
        // It then serves its owner.
        Member::Absent | Member::Null => {
            return match (owner, row.get("owner")) {
                (Some(owner), _) => Reaches::Fonso(owner.clone()),
                (None, Member::Absent | Member::Null) => Reaches::Nobody,
                (None, _) => Reaches::Unknown,
            };
        }
        _ => row.object("audience"),
    };
    let Some(from) = from else {
        return Reaches::Unknown;
    };
    match from.text("kind").as_deref() {
        Some("global") => Reaches::EveryFonso,
        Some("workspace") => Reaches::Workspace {
            id: from.id("id"),
            name: line(&from, "name", limits::NAME),
        },
        Some("agent") => {
            (from.id("id")).map_or(Reaches::Unknown, |id| Reaches::Fonso(FonsoId::from(&*id)))
        }
        _ => Reaches::Unknown,
    }
}

/// The parts of a name, if each of them makes sense. Otherwise its text, in which the times are in UTC.
fn read_name(name: &Members<'_>) -> Option<Name> {
    let parts = || {
        let parts = name.list("parts")?;
        if parts.len() > limits::PARTS {
            return None;
        }
        let mut left = limits::NAME;
        let mut all = Vec::with_capacity(parts.len());
        for raw in parts {
            let part = Members::of(raw)?;
            let at = moment(&part, "time_ms");
            match (part.text("text"), part.get("time_ms")) {
                (Some(text), Member::Absent | Member::Null) => {
                    // The spaces at its ends keep it apart from the moment beside it.
                    let (text, length) = piece(&text, left);
                    left -= length;
                    if !text.is_empty() {
                        all.push(NamePart::Text(TheirWords(text.into())));
                    }
                }
                (None, _) => all.push(NamePart::At { at: at? }),
                (Some(_), _) => return None,
            }
        }
        let says_something = (all.iter()).any(|part| match part {
            NamePart::Text(text) => !text.as_str().trim().is_empty(),
            NamePart::At { .. } => true,
        });
        says_something.then(|| Name { parts: all.into() })
    };
    parts().or_else(|| line(name, "text", limits::NAME).map(plain_name))
}

/// A piece of a name with its spaces, and how many characters of it were taken.
fn piece(text: &str, most: usize) -> (String, usize) {
    let mut cut: String = (text.chars().take(most))
        .map(|one| if one.is_control() { ' ' } else { one })
        .collect();
    let length = cut.chars().count();
    if text.chars().nth(most).is_some() && most > 0 {
        cut.push('…');
    }
    // The rest of the characters that mislead goes the same way as everywhere, and the spaces at the ends come back.
    let is_blank = cut.trim().is_empty();
    let clean = match readable(&cut, limits::NAME + 1) {
        Some(inner) if !is_blank => {
            let before = &cut[..cut.len() - cut.trim_start().len()];
            let after = &cut[cut.trim_end().len()..];
            format!("{before}{inner}{after}")
        }
        _ => cut,
    };
    (clean, length)
}

pub(crate) fn plain_name(words: TheirWords) -> Name {
    Name {
        parts: [NamePart::Text(words)].into(),
    }
}

/// When it runs, and whether that is once at a fixed moment.
fn fires(row: &Members<'_>) -> (Fires, Option<Option<Millis>>) {
    let line = line(row, "trigger", limits::TEXT);
    let mut once = None;
    let on = row.object("when").and_then(|when| {
        let events = when.list("events");
        // Something that is there and can't be read may start it, too, and then nothing here says all of it.
        if when.has("events") && events.is_none() {
            return None;
        }
        let events = events.unwrap_or_default();
        if !when.has("schedule") {
            let [event] = events[..] else { return None };
            let event = Members::of(event)?;
            return when.is_true("repeats").then_some(FiresOn::Event {
                module: event.id("module")?,
                name: event.id("name")?,
            });
        }
        let schedule = when.object("schedule")?;
        if !events.is_empty() {
            return None;
        }
        let text = |name: &str| schedule.text(name).filter(|text| !text.is_empty());
        match (text("at"), text("cron"), text("interval")) {
            (Some(at), None, None) if when.is_false("repeats") => {
                let at = read_moment(&at);
                once = Some(at);
                at.map(|at| FiresOn::Once { at })
            }
            (None, Some(cron), None) if when.is_true("repeats") => {
                let (days, hour, minute) = match read_cron(&cron)? {
                    Cron::Every(seconds) => return Some(FiresOn::Every { seconds }),
                    Cron::At(days, hour, minute) => (days, hour, minute),
                };
                let zone = match schedule.get("tz") {
                    Member::Absent | Member::Null => "UTC".into(),
                    _ => schedule.id("tz")?,
                };
                Some(match days {
                    Days::One(day) => FiresOn::Weekly {
                        day,
                        hour,
                        minute,
                        zone,
                    },
                    Days::All | Days::Weekdays => FiresOn::Daily {
                        on_weekdays: days == Days::Weekdays,
                        hour,
                        minute,
                        zone,
                    },
                })
            }
            (None, None, Some(interval)) if when.is_true("repeats") && !schedule.has("tz") => {
                read_interval(&interval).map(|seconds| FiresOn::Every { seconds })
            }
            _ => None,
        }
    });
    let on = on.unwrap_or(FiresOn::AsItSays);
    (Fires { on, line }, once)
}

fn update(row: &Members<'_>, decline: Option<Decline>) -> Option<Update> {
    if let Some(decline) = decline {
        return Some(Update::NotInstalled(decline));
    }
    let update = row.object("update_pending")?;
    let version = update.number("version").filter(|version| *version > 0)?;
    if is(&update, "waiting_on", "keys") {
        return Some(Update::WaitsForKey { version });
    }
    if update.id("card_id").is_some() {
        return Some(Update::WaitsForApproval { version });
    }
    let code = update.text("code").filter(|code| !code.trim().is_empty())?;
    Some(match code.as_str() {
        "secret_vault_choice_required" => Update::NeedsKey { version },
        _ => Update::NotAsked { version },
    })
}

fn keys(row: &Members<'_>, waits: bool, decline: Option<Decline>) -> Arc<[KeyNeeded]> {
    let list = if waits {
        row.list("connect_needed")
    } else {
        let update = row.object("update_pending");
        (update.filter(|update| decline.is_none() && is(update, "waiting_on", "keys")))
            .and_then(|update| update.list("connect_needed"))
    };
    let key = |raw| {
        let key = Members::of(raw)?;
        Some(KeyNeeded {
            provider: key.id("provider")?,
            connection: line(&key, "name", limits::NAME)?,
            until: moment(&key, "expires_at_ms"),
        })
    };
    let list = list.unwrap_or_default().into_iter().take(limits::FEW);
    list.filter_map(key).collect()
}

/// Anything but a list with words that are known allows nothing.
fn allowed(row: &Members<'_>) -> Option<Offer> {
    let list = match row.get("allowed_actions") {
        Member::Absent => return None,
        _ => row.list("allowed_actions").unwrap_or_default(),
    };
    let mut offer = Offer::default();
    for raw in list {
        match raw.get() {
            r#""pause""# => offer.pause = true,
            r#""resume""# => offer.resume = true,
            r#""uninstall""# => offer.uninstall = true,
            _ => {}
        }
    }
    Some(offer)
}

/// The texts among the parameters: all of them for the search, and those that somebody has written for the card.
fn params(
    row: &Members<'_>,
    is_reminder: bool,
) -> (Arc<str>, Arc<[TheirWords]>, Option<ReminderNote>) {
    fn collect(value: &Value, take: &mut impl FnMut(&str)) {
        match value {
            Value::String(text) => take(text),
            Value::Array(all) => all.iter().for_each(|one| collect(one, take)),
            Value::Object(members) => members.values().for_each(|one| collect(one, take)),
            _ => {}
        }
    }
    let Member::Value(raw) = row.get("params") else {
        return Default::default();
    };
    let Ok(params) = serde_json::from_str::<Value>(raw.get()) else {
        return Default::default();
    };
    let mut said = String::new();
    let mut left = limits::PARAMS;
    let mut written = Vec::new();
    let mut reminder_note = None;
    let mut left_on_card = limits::WORDS_ON_CARD;
    let mut take = |text: &str, is_note| {
        if left > 0
            && let Some(text) = readable(text, left)
        {
            left -= text.chars().count().min(left);
            if !said.is_empty() {
                said.push('\n');
            }
            said.push_str(&text);
        }
        let mut slot = None;
        if left_on_card > 0
            && (is_note || is_written(text))
            && let Some(text) = readable(text, left_on_card)
        {
            left_on_card -= text.chars().count().min(left_on_card);
            slot = Some(written.len());
            written.push(TheirWords(text.into()));
        }
        if is_note {
            reminder_note = crate::words::prose(text, limits::PARAMS).map(|full| ReminderNote {
                slot,
                full: TheirWords(full.into()),
            });
        }
    };
    match &params {
        Value::Object(members) if is_reminder => {
            for (name, value) in members {
                if name == "note"
                    && let Some(note) = value.as_str()
                {
                    take(note, true);
                } else {
                    collect(value, &mut |text| take(text, false));
                }
            }
        }
        _ => collect(&params, &mut |text| take(text, false)),
    }
    (said.into(), written.into(), reminder_note)
}
