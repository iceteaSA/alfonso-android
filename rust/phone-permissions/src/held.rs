//! One permission as one computer sent it, read once. Everything that neither time nor another computer can change is
//! decided here.

use std::sync::Arc;

use phone_merge::Millis;
use phone_wire::paths::{is_absolute, last_part};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{
    json::{Member, Members},
    limits,
    mail::{MailScope, is_about_mail, is_hex, mail_scope},
    rows::{AllowedState, Effect, MailTo, RemovalState, TheirWords, Waiting},
    words::{self, folded, has_address, readable},
};

/// The module for apps and websites.
pub(crate) const SERVICES: &str = "plexus";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Held {
    pub id: Arc<str>,
    pub text: Text,
    /// The name that the computer gives a Fonso, or that an installed module claims to have. It isn't a part of what is read
    /// on the row: for a Fonso the phone's own name is better, and for a module all its rows decide together.
    pub label: Option<Arc<str>>,
    pub shared: Option<Shared>,
    /// A revoke is kept until the module can do it.
    pub pending: Option<Pending>,
    pub kept: Option<HeldKept>,
    /// Only on a permission. The ids are each computer's own, so it doesn't belong to what is compared to join two rows.
    pub stop: Option<Stop>,
    /// It's there and doesn't count on this computer yet. Each computer decides that for itself.
    pub waiting: Option<Waiting>,
    /// A refusal that isn't of this computer alone. It only goes with a signature, also when [`shared`](Self::shared) can't be read.
    pub needs_a_lift: bool,
    /// Approvals' whole sentence about a refusal of all computers. It isn't compared to join two rows, because an older computer doesn't
    /// say it, and each one puts its own names in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<TheirWords>,
    /// Why it's in force and doesn't work now, by the word of its module. Each computer has its own programs, so it isn't compared to join
    /// two rows either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<TheirWords>,
    /// What the service filed, only for showing. It is not part of the text that compares two copies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phrases: Option<Arc<serde_json::Value>>,
    #[serde(skip)]
    has_private_phrases: bool,
    /// The subject, for the order. Neither this nor the next is on the disk.
    #[serde(skip)]
    pub order: Arc<str>,
    /// Everything that a search looks through.
    #[serde(skip)]
    pub search: Arc<str>,
}

/// A revoke that is kept. It has a type of its own, because a nested `Option` doesn't come back from the disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Pending {
    pub since: Option<Millis>,
}

/// What keeps a permission from counting: a refusal on the same computer that covers all of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Stop {
    /// The row of the same module with this id, as far as there is one.
    By(Arc<str>),
    /// Which one can't be read.
    Unclear,
}

/// Everything that a person reads of a permission, and that decides under whom it stands and what is offered.
///
/// Two computers that send the same permission make one row only while all of this is the same.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Text {
    pub holder: Holder,
    pub held_by: Option<TheirWords>,
    pub subject: TheirWords,
    pub sentence: Option<TheirWords>,
    pub kind: Kind,
    pub effect: Effect,
    pub broad: bool,
    pub methods: Arc<[Arc<str>]>,
    pub expires_at: Option<Millis>,
    pub ends_with_holder: bool,
    /// What the module says about the time after its removal.
    pub removal_note: Option<TheirWords>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) enum Holder {
    Fonso(Arc<str>),
    FonsoAndWorkers(Arc<str>),
    /// A worker of this Fonso.
    Worker(Arc<str>),
    AnyFonso,
    Project(Arc<str>),
    Module,
    /// A module that the person has installed and that isn't one of CortexKit's, with its id.
    Installed(Arc<str>),
    Program,
    Flow,
    Operator,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Kind {
    Ordinary,
    /// A rule of the module for apps and websites. The page of a connection shows it, too.
    ServiceRule,
    /// `None` if it can't be read.
    Mail(Option<MailScope>),
}

impl Holder {
    /// Whether it's a Fonso, which asks again when it needs something once more.
    pub(crate) fn is_a_fonso(&self) -> bool {
        matches!(
            self,
            Self::Fonso(_) | Self::FonsoAndWorkers(_) | Self::Worker(_)
        )
    }
}

/// What makes the same permission of several computers one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Shared {
    pub grant: Grant,
    /// The digest of the signed record, by which it's named when something new is to be signed. Two computers can hold the same
    /// permission in two records for a while, when two devices have signed it.
    pub record: Option<Arc<str>>,
    /// It's for every computer of the person, also for later ones, and not for a list of them.
    pub everywhere: bool,
    pub computers: Arc<[Told]>,
    /// There are more computers than can be read.
    pub more: bool,
}

/// One grant can hold many rows, so both ids are needed to name one.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) struct Grant {
    pub id: Arc<str>,
    pub row_key: Arc<str>,
    /// It's the id of a refusal. Those have ids of their own, and one could be the same as that of a permission.
    pub refuses: bool,
}

/// What a computer says about a permission on another one, or on itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Told {
    pub machine: Arc<str>,
    pub name: Option<Arc<str>>,
    pub itself: bool,
    pub state: AllowedState,
    /// The higher, the newer.
    pub revision: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum HeldKept {
    Here,
    Removing(Arc<[Removal]>),
    Everywhere(Arc<[Removal]>),
    /// How it stands on each computer is said by [`Shared::computers`].
    Failed {
        /// The computer sends the removal to the module once more when it's asked again.
        can_repeat: bool,
    },
    Unreadable,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Removal {
    pub machine: Arc<str>,
    pub name: Option<Arc<str>>,
    pub state: RemovalState,
}

/// Why a row can't be shown.
pub(crate) struct Unreadable {
    /// Its id, if at least that can be read. Then it's no proof that another row is gone or not.
    pub id: Option<Arc<str>>,
}

pub(crate) fn read_row(raw: &RawValue, module: &str) -> Result<Held, Unreadable> {
    let Some(row) = Members::of(raw) else {
        return Err(Unreadable { id: None });
    };
    let id = row.id("id").ok_or(Unreadable { id: None })?;
    let mut held = held(&row, module, id.clone()).ok_or(Unreadable { id: Some(id) })?;
    if let Member::Value(words) = row.get("words") {
        held.phrases = phone_causes::filed::phrases(words.get()).map(|words| {
            Arc::new(serde_json::json!({"subject_label": row.text("subject_label"), "scope_label": row.text("scope_label"),
                "removal_note": row.text("removal_note"), "line": row.text("line"),
                "problem": row.object("problem").and_then(|problem| problem.text("text")).map(|text| serde_json::json!({"text": text})), "words": words}))
        });
        held.has_private_phrases = held.phrases.is_none();
    } else if matches!(row.get("words"), Member::Unclear) {
        held.has_private_phrases = true;
    }
    Ok(held)
}

fn held(row: &Members<'_>, module: &str, id: Arc<str>) -> Option<Held> {
    // A revoke goes to the module that sent the row. One with another name in it would end something else.
    if row.text("module")? != module {
        return None;
    }
    let scope = row.text("scope")?;
    let label = |name| Some(readable(&row.text(name)?, limits::TEXT));
    let (subject, sentence) = (label("subject_label")?, label("scope_label")?);
    let (subject, sentence) = match (subject, sentence) {
        (Some(subject), sentence) => {
            let says_more = sentence.filter(|sentence| *sentence != subject);
            (subject, says_more)
        }
        // Something has to stand on the row, and this is the module's own sentence, too.
        (None, Some(sentence)) => (sentence, None),
        (None, None) => return None,
    };
    let effect = match row.get("effect") {
        Member::Absent => Effect::Allowed,
        _ if row.text("effect").as_deref() == Some("deny") => Effect::Refused,
        _ => Effect::Unknown,
    };
    let is_rule = module == SERVICES && matches!(scope.as_str(), "action_rule" | "target_rule");
    let kind = if is_rule {
        Kind::ServiceRule
    } else if is_about_mail(&scope) {
        Kind::Mail(mail_scope(row, module, &scope, effect))
    } else {
        Kind::Ordinary
    };
    let Who {
        holder,
        held_by,
        label,
    } = who(row, is_rule)?;
    let shared = (row.object("fleet")).and_then(|fleet| shared(&fleet, effect));
    let has_fleet = !matches!(row.get("fleet"), Member::Absent | Member::Null);
    let pending = (row.object("revoke_pending")).map(|pending| Pending {
        since: pending.number("requested_at_ms"),
    });
    let kept = kept(row, shared.as_ref());
    let mut held = Held {
        id,
        text: Text {
            holder,
            held_by: held_by.map(TheirWords),
            subject: TheirWords(subject.into()),
            sentence: sentence.map(|sentence| TheirWords(sentence.into())),
            kind,
            effect,
            broad: effect == Effect::Allowed && row.text("group").as_deref() == Some("danger"),
            methods: methods(row).unwrap_or_default().into(),
            expires_at: row.number("expires_at_ms"),
            ends_with_holder: row.is_true("ends_with_holder"),
            // It's a warning before a press, so one that breaks the contract is cut and not left out.
            removal_note: (row.text("removal_note"))
                .and_then(|note| readable(&note, limits::MESSAGE))
                .map(|note| TheirWords(note.into())),
        },
        label,
        shared,
        pending,
        kept,
        stop: stop(row).filter(|_| effect == Effect::Allowed),
        waiting: waiting(row),
        needs_a_lift: effect == Effect::Refused && has_fleet,
        line: (row.text("line").filter(|_| effect == Effect::Refused))
            .and_then(|line| readable(&line, limits::TEXT))
            .map(|line| TheirWords(line.into())),
        // Its `reason` is for tests. Without a text there's nothing to say.
        problem: (row.object("problem"))
            .and_then(|problem| readable(&problem.text("text")?, limits::TEXT))
            .map(|text| TheirWords(text.into())),
        phrases: None,
        has_private_phrases: false,
        order: "".into(),
        search: "".into(),
    };
    held.fold();
    Some(held)
}

impl Held {
    /// Makes what the order and the search compare. A row from the disk needs it, too.
    pub(crate) fn fold(&mut self) {
        let text = &self.text;
        self.order = folded(text.subject.as_str()).into();
        let mut all = self.order.to_string();
        let mut add = |more: &str| {
            all.push('\n');
            all.push_str(&folded(more));
        };
        (text.sentence.iter()).for_each(|sentence| add(sentence.as_str()));
        (self.line.iter()).for_each(|line| add(line.as_str()));
        (self.problem.iter()).for_each(|problem| add(problem.as_str()));
        (text.held_by.iter()).for_each(|name| add(name.as_str()));
        self.add_search_names(&mut all);
        self.search = all.into();
    }

    pub(crate) fn add_search_names(&self, all: &mut String) {
        let text = &self.text;
        let mut add = |more: &str| {
            all.push('\n');
            all.push_str(&folded(more));
        };
        text.methods.iter().for_each(|method| add(method));
        if let Kind::Mail(Some(mail)) = &text.kind {
            add(&mail.account);
            mail.from.iter().for_each(|from| add(from));
            match &mail.to {
                MailTo::Address(to) | MailTo::AnyoneAt(to) | MailTo::RepliesTo(to) => add(to),
                MailTo::Anyone => {}
            }
        }
    }

    /// Whether it may have a mail address in it. Such a row isn't written to the disk.
    pub(crate) fn is_private(&self) -> bool {
        let text = &self.text;
        let words = [
            Some(&text.subject),
            text.sentence.as_ref(),
            self.line.as_ref(),
            self.problem.as_ref(),
            text.held_by.as_ref(),
            text.removal_note.as_ref(),
        ];
        self.has_private_phrases
            || self.phrases.as_deref().is_some_and(has_private_value)
            || matches!(text.kind, Kind::Mail(_))
            || (words.into_iter().flatten()).any(|words| has_address(words.as_str()))
            || self.label.as_deref().is_some_and(has_address)
    }

    /// Whether this version of the app removes such a row at all. Without a refusal more is allowed, so the person has to
    /// be able to read what it forbids. A permission can always go, because then less is allowed.
    pub(crate) fn is_for_the_phone(&self) -> bool {
        match self.text.effect {
            Effect::Allowed => true,
            Effect::Refused => {
                self.text.kind != Kind::Mail(None)
                    && (!self.needs_a_lift || self.signed_record().is_some())
            }
            Effect::Unknown => false,
        }
    }

    /// The signed record that this row belongs to, if it can be named.
    pub(crate) fn signed_record(&self) -> Option<&Arc<str>> {
        self.shared.as_ref()?.record.as_ref()
    }

    /// Whether the person can confirm it, so that it counts on this computer, too.
    pub(crate) fn is_confirmable(&self) -> bool {
        self.text.effect == Effect::Allowed
            && self.waiting == Some(Waiting::NeedsCheck)
            && self.signed_record().is_some()
            && self.kept.is_none()
            && self.pending.is_none()
    }

    /// Whether this is still what somebody has pressed on. How far the other computers are may differ.
    pub(crate) fn is_still(&self, pressed: &Self) -> bool {
        self.text == pressed.text
            && self.grant() == pressed.grant()
            && self.signed_record() == pressed.signed_record()
            && self.waiting == pressed.waiting
            && self.needs_a_lift == pressed.needs_a_lift
            && self.kept == pressed.kept
            && self.pending == pressed.pending
    }

    /// Whether it can be removed, as far as this row says.
    pub(crate) fn is_revocable(&self) -> bool {
        let is_open = self.kept.is_none() || self.is_repeatable();
        self.is_for_the_phone() && is_open && self.pending.is_none()
    }

    /// It's removed on this computer, and nobody knows whether the others have heard of it. The same removal can be asked for
    /// once more, and there's nothing else left to remove here.
    pub(crate) fn is_repeatable(&self) -> bool {
        self.kept == Some(HeldKept::Failed { can_repeat: true })
    }

    pub(crate) fn grant(&self) -> Option<&Grant> {
        self.shared.as_ref().map(|shared| &shared.grant)
    }
}

fn has_private_value(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::String(text) => has_address(text),
        serde_json::Value::Array(items) => items.iter().any(has_private_value),
        serde_json::Value::Object(items) => items
            .iter()
            .any(|(key, value)| has_address(key) || has_private_value(value)),
        _ => false,
    }
}

struct Who {
    holder: Holder,
    held_by: Option<Arc<str>>,
    label: Option<Arc<str>>,
}

/// `None` if nobody can say who holds it.
fn who(row: &Members<'_>, is_rule: bool) -> Option<Who> {
    let from = row.object("holder")?;
    let kind = from.text("kind").filter(|kind| !kind.trim().is_empty())?;
    // A guess would say that the Fonso alone has it.
    let with_workers = match from.get("workers") {
        Member::Absent | Member::Null => false,
        Member::Unclear => return None,
        Member::Value(raw) => serde_json::from_str(raw.get()).ok()?,
    };
    let label = name(&from, "label");
    // A row that names two Fonsos belongs to neither of them.
    let fonso = match (row.id("agent_id"), from.id("agent_id")) {
        (Some(one), Some(other)) => (one == other).then_some(one),
        (one, other) => one.or(other),
    };
    let names_fonso = row.has("agent_id") || from.has("agent_id");
    let group = |holder, held_by| Who {
        holder,
        held_by,
        label: None,
    };
    Some(match (kind.as_str(), fonso) {
        ("agent", Some(fonso)) => Who {
            holder: if with_workers {
                Holder::FonsoAndWorkers(fonso)
            } else {
                Holder::Fonso(fonso)
            },
            held_by: None,
            label,
        },
        ("worker", Some(fonso)) => Who {
            holder: Holder::Worker(fonso),
            held_by: None,
            // The label is the worker's and not the Fonso's.
            label: None,
        },
        ("any", _) if is_rule && !names_fonso => group(Holder::AnyFonso, None),
        ("every_agent", _) if !names_fonso => group(Holder::AnyFonso, None),
        ("project", _) => match from.id("project_root").filter(|root| is_absolute(root)) {
            Some(root) => {
                let last = readable(last_part(&root), limits::NAME);
                let named = label.or_else(|| last.map(Into::into));
                group(Holder::Project(root), named)
            }
            None => group(Holder::Other, label),
        },
        ("module", _) if name(&from, "module_id").is_some() => {
            group(Holder::Module, label.or_else(|| name(&from, "module_id")))
        }
        ("installed_module", _) => match from.id("module_id").filter(|id| is_plain(id)) {
            Some(id) => Who {
                label: label.filter(|label| *label != id),
                holder: Holder::Installed(id),
                held_by: None,
            },
            // The name is only what the module claims, so without a good id it's not what stands there.
            None => group(Holder::Other, name(&from, "module_id")),
        },
        ("enrolled", _) if name(&from, "name").is_some() => {
            group(Holder::Program, label.or_else(|| name(&from, "name")))
        }
        ("flow", _) => group(Holder::Flow, label),
        ("operator", _) => group(Holder::Operator, label),
        _ => group(Holder::Other, label),
    })
}

/// Whether an id can be shown as it stands.
fn is_plain(id: &str) -> bool {
    words::message(id, limits::NAME).is_some()
}

fn stop(row: &Members<'_>) -> Option<Stop> {
    match row.get("stopped_by") {
        Member::Absent | Member::Null => None,
        _ => Some(row.id("stopped_by").map_or(Stop::Unclear, Stop::By)),
    }
}

fn waiting(row: &Members<'_>) -> Option<Waiting> {
    if matches!(row.get("waiting"), Member::Absent | Member::Null) {
        return None;
    }
    let reason = (row.object("waiting")).and_then(|waiting| waiting.text("reason"));
    Some(match reason.as_deref() {
        Some("needs_check") => Waiting::NeedsCheck,
        _ => Waiting::Other,
    })
}

fn name(from: &Members<'_>, member: &str) -> Option<Arc<str>> {
    readable(&from.text(member)?, limits::NAME).map(Into::into)
}

/// `None` if the list can't be read. The row then looks broader than it is, never narrower.
fn methods(row: &Members<'_>) -> Option<Vec<Arc<str>>> {
    let list = row.list("methods")?;
    if list.len() > limits::METHODS {
        return None;
    }
    let one = |raw: &RawValue| {
        let method: String = serde_json::from_str(raw.get()).ok()?;
        readable(&method, limits::NAME).map(Into::into)
    };
    list.into_iter().map(one).collect()
}

/// The immutable identifiers that a revoke sends back to Approvals.
pub(crate) fn grant(fleet: &Members<'_>, refuses: bool) -> Option<Grant> {
    let (own, other) = match refuses {
        true => ("deny_id", "grant_id"),
        false => ("grant_id", "deny_id"),
    };
    if fleet.has(other) {
        return None;
    }
    Some(Grant {
        id: fleet.id(own).filter(|id| is_hex(id, 32))?,
        row_key: fleet.id("row_key")?,
        refuses,
    })
}

/// If the fleet details can't be read, a denial is shown without a revoke option, and an allow is treated as local.
fn shared(fleet: &Members<'_>, effect: Effect) -> Option<Shared> {
    let refuses = effect == Effect::Refused;
    let grant = grant(fleet, refuses)?;
    let record = fleet.id("record_digest").filter(|id| is_hex(id, 64));
    if refuses && record.is_none() {
        return None;
    }
    // Then how it stands on each computer is in another member.
    let everywhere = fleet.text("computers").as_deref() == Some("fleet");
    let sent = fleet.list(if everywhere { "states" } else { "computers" });
    let mut computers: Vec<Told> = Vec::new();
    let mut more = sent.is_none();
    for raw in sent.unwrap_or_default() {
        match told(raw) {
            Some(one)
                if computers.len() < limits::COMPUTERS
                    && computers.iter().all(|other| other.machine != one.machine) =>
            {
                computers.push(one);
            }
            _ => more = true,
        }
    }
    Some(Shared {
        grant,
        record,
        everywhere,
        computers: computers.into(),
        more,
    })
}

fn told(raw: &RawValue) -> Option<Told> {
    let from = Members::of(raw)?;
    Some(Told {
        machine: from.id("machine_id")?,
        name: name_of_computer(&from),
        itself: from.is_true("this_computer"),
        state: match from.text("state").as_deref() {
            Some("applied") => AllowedState::Active,
            Some("removed") => AllowedState::Removed,
            Some("expired") => AllowedState::Expired,
            Some("superseded") => AllowedState::Replaced,
            Some("queued") => AllowedState::Queued,
            Some("pending") => AllowedState::Pending,
            Some("unconfirmed") => AllowedState::NotConfirmed,
            Some("refused") => AllowedState::Refused,
            _ => AllowedState::Other,
        },
        revision: from.number("revision"),
    })
}

/// `None` also when the text there is only a sentence about not knowing it.
fn name_of_computer(from: &Members<'_>) -> Option<Arc<str>> {
    if from.text("name_source").as_deref() == Some("unknown") {
        return None;
    }
    name(from, "name")
}

fn kept(row: &Members<'_>, shared: Option<&Shared>) -> Option<HeldKept> {
    match row.get("revoke") {
        Member::Absent | Member::Null => return None,
        Member::Unclear => return Some(HeldKept::Unreadable),
        Member::Value(_) => {}
    }
    if row.object("revoke_pending").is_some() {
        // The module hasn't confirmed the removal, so it isn't removed here either.
        return None;
    }
    let read = || {
        let revoke = row.object("revoke")?;
        match revoke.text("scope")?.as_str() {
            "this_computer" => Some(HeldKept::Here),
            "all_computers" if revoke.has("failed") => {
                let known = shared.is_some_and(|shared| !shared.computers.is_empty());
                // Approvals' own word for a module that has removed it and said nothing about the others. The codes of the
                // modules themselves are final.
                let code = (revoke.object("failed")).and_then(|failed| failed.text("code"));
                let can_repeat = code.as_deref() == Some("no_removal_record");
                (known && !revoke.has("complete")).then_some(HeldKept::Failed { can_repeat })
            }
            "all_computers" => {
                let list = revoke.list("computers")?;
                if list.is_empty() || list.len() > limits::COMPUTERS {
                    return None;
                }
                let on: Arc<[Removal]> = list.into_iter().map(removal).collect::<Option<_>>()?;
                match revoke.get("complete") {
                    Member::Absent => return Some(HeldKept::Removing(on)),
                    Member::Value(raw) if raw.get() == "false" => {
                        return Some(HeldKept::Removing(on));
                    }
                    _ => {}
                }
                // "Removed on all computers" needs every word of it: all have done it, and they are all that there are.
                let done = |machine: &str| {
                    let mut named = on.iter().filter(|one| *one.machine == *machine);
                    named.any(|one| one.state == RemovalState::Removed)
                };
                let all = shared.is_some_and(|shared| {
                    !shared.more && shared.computers.iter().all(|one| done(&one.machine))
                });
                let is_complete = revoke.is_true("complete")
                    && all
                    && on.iter().all(|one| one.state == RemovalState::Removed);
                is_complete.then(|| HeldKept::Everywhere(on.clone()))
            }
            _ => None,
        }
    };
    Some(read().unwrap_or(HeldKept::Unreadable))
}

fn removal(raw: &RawValue) -> Option<Removal> {
    let from = Members::of(raw)?;
    Some(Removal {
        machine: from.id("machine_id")?,
        name: name_of_computer(&from),
        state: match from.text("state")?.as_str() {
            "applied" => RemovalState::Removed,
            "queued" => RemovalState::Queued,
            "pending" => RemovalState::Pending,
            "unconfirmed" => RemovalState::NotConfirmed,
            _ => RemovalState::Other,
        },
    })
}
