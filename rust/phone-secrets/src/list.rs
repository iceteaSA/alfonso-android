//! `secret.list`, read once. Each row is read by itself: one that can't be read is counted, and its neighbours stay.
//!
//! The vault never sends a secret, a part of one or a digest of one. What is read here is all that there is.

use std::{collections::BTreeMap, sync::Arc};

use phone_merge::Millis;
use phone_permissions::readable;
use phone_signed::SyncedVersion;
use sentences::Sentence;
use serde::Deserialize;
use serde_json::{Value, value::RawValue};

use crate::{
    address::Rule,
    editing::Told,
    limits,
    place::Place,
    rows::{Broken, Destination, Holder, Lasts, Program, SecretKind, Used},
    wire::{Unexpected, is_hex, is_member, is_ulid, object, present},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct List {
    /// The computers share their permissions.
    pub is_shared: bool,
    /// Not all permissions have arrived yet, so none is in the list.
    pub is_catching_up: bool,
    /// By name.
    pub secrets: Vec<Secret>,
    pub ssh_keys: Vec<HeldKey>,
    pub others: Vec<Other>,
    pub programs_elsewhere: Vec<OtherProgram>,
    /// What other computers say that they allowed, and this vault can't check. Never a part of the permissions above.
    pub reports: Vec<Report>,
    /// The vault couldn't read which revocations still need confirmation from another computer.
    pub shown_grants_incomplete: bool,
    /// So many reports can't be read. They say nothing about [`Self::unreadable`], by which the end of a change is decided.
    pub unreadable_reports: u32,
    /// The computer's vault takes an address with a port, and one that is a number. Older versions don't, and nothing but this list
    /// says whether this one does.
    pub takes_ports: bool,
    pub unreadable: u32,
    /// So many of these say that they are kept on this computer only.
    pub unreadable_only_here: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Secret {
    pub name: Arc<str>,
    pub incarnation: Arc<str>,
    /// The vault's own word. The statement of a delete has the same one.
    pub kind: Arc<str>,
    pub used: Used,
    pub broken: Option<Broken>,
    pub only_here: bool,
    /// The names of their vaults.
    pub waiting: Vec<Arc<str>>,
    /// The versions that the computers share, if the vault says them.
    pub versions: Option<Vec<SyncedVersion>>,
    /// The vault says that there are versions, and they can't be read. A change that has to name them can't be made.
    pub has_unclear_versions: bool,
    /// The computers have different values under this name, and nobody has chosen one yet.
    pub is_in_conflict: bool,
    /// The row as the vault has sent it, for the rules of changing it. Only for a kind that can be changed.
    pub row: Option<Arc<str>>,
    /// What these rules say of it.
    pub told: Told,
    pub grants: Grants,
}

/// The permissions of one row, and how many more there are that can't be read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Grants {
    pub rows: Vec<Grant>,
    pub unreadable: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Grant {
    pub id: Arc<str>,
    /// Which websites it covers, if it covers fewer than its secret.
    pub covers: Option<Sentence>,
    pub digest: Option<Arc<str>>,
    pub holder: Holder,
    pub lasts: Lasts,
    pub ends_at: Option<Millis>,
    pub used_at: Option<Millis>,
    pub methods: Vec<Arc<str>>,
    pub sign_in: bool,
    pub program: Option<Program>,
    pub state: GrantState,
    /// The vault says itself that it's being removed.
    pub is_removing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GrantState {
    Live,
    Held,
    Removed,
    Unconfirmed,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HeldKey {
    pub id: Arc<str>,
    pub fingerprint: Arc<str>,
    pub grants: Grants,
}

/// The permissions for one secret on one other computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Other {
    /// The name of its vault.
    pub computer: Arc<str>,
    pub name: Arc<str>,
    pub may_differ: bool,
    pub grants: Grants,
}

/// A permission that another computer says it applied. This vault doesn't know the device that signed it, so the report neither
/// proves who approved it nor that it still works.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Report {
    /// The name of the vault of the computer that says so.
    pub computer: Arc<str>,
    /// The secret there. One with this name in this vault is another one.
    pub name: Arc<str>,
    pub grant: Grant,
    /// The digest of the signed record. A report without one can't be named in a request, so it isn't read.
    pub digest: Arc<str>,
    /// Which installation of an automation has it.
    pub install: Option<Arc<str>>,
    /// This vault would begin to end it.
    pub can_revoke: bool,
}

impl Report {
    /// What a request has to name, all three together.
    pub fn target(&self) -> (&str, &str, &str) {
        (&self.computer, &self.grant.id, &self.digest)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OtherProgram {
    pub computer: Arc<str>,
    pub name: Arc<str>,
    pub targets: Vec<Program>,
    pub versions: Option<Vec<SyncedVersion>>,
}

impl Secret {
    pub fn secret_kind(&self) -> SecretKind {
        match &*self.kind {
            "agent_api_key" => SecretKind::Key,
            "site_login" => SecretKind::Login,
            "local_program" => SecretKind::Sudo,
            _ => SecretKind::Other,
        }
    }
}

impl Grant {
    /// Whether both say the same to a person. When it was used last, and how it stands, can change while they read.
    pub fn is_same(&self, other: &Self) -> bool {
        (&self.id, &self.digest, &self.holder, &self.lasts)
            == (&other.id, &other.digest, &other.holder, &other.lasts)
            && (self.ends_at, &self.methods, &self.program)
                == (other.ends_at, &other.methods, &other.program)
            && self.sign_in == other.sign_in
    }

    /// Whether `secret.revoke_grant` is offered for it at all. An automation loses its permission with its version.
    pub fn is_for_the_phone(&self) -> bool {
        !matches!(self.holder, Holder::Automation { .. })
            && (is_ulid(&self.id) || is_hex(&self.id, 32))
    }
}

impl List {
    pub fn read(raw: &RawValue) -> Result<Self, Unexpected> {
        #[derive(Deserialize)]
        struct Wire<'a> {
            #[serde(default, deserialize_with = "present")]
            mode: Option<Value>,
            catch_up: Option<CatchUp>,
            #[serde(borrow)]
            secrets: Vec<&'a RawValue>,
            #[serde(borrow)]
            ssh_keys: Option<Vec<&'a RawValue>>,
            #[serde(borrow)]
            other_computers: Option<Vec<&'a RawValue>>,
            #[serde(borrow)]
            programs_elsewhere: Option<&'a RawValue>,
            // A `null` in its place is something that can't be read, and not the same as a vault that has nothing to report.
            #[serde(borrow, default, deserialize_with = "present")]
            shown_grants: Option<&'a RawValue>,
            #[serde(borrow)]
            shown_grants_incomplete: Option<&'a RawValue>,
            // Whatever it says in another form, it doesn't say yes.
            #[serde(borrow)]
            rule_ports: Option<&'a RawValue>,
        }
        #[derive(Deserialize)]
        struct CatchUp {
            complete: bool,
        }
        let wire: Wire<'_> = object(raw, "a list")?;
        let is_shared = match wire.mode {
            None => false,
            Some(mode) if mode == "fleet" => true,
            Some(_) => return Err(Unexpected("another way to keep secrets")),
        };
        let is_catching_up = match (is_shared, wire.catch_up) {
            (false, _) => false,
            (true, Some(catch_up)) => !catch_up.complete,
            (true, None) => return Err(Unexpected("no word whether all permissions are there")),
        };
        let mut unreadable = 0;
        let mut unreadable_only_here = 0;
        let mut secrets: Vec<Secret> = Vec::new();
        for raw in wire.secrets {
            match secret(raw, is_shared) {
                // Two rows with one name: nobody can say which one a delete would be about.
                Some(one)
                    if secrets.len() < limits::ROWS
                        && secrets.iter().all(|other| other.name != one.name) =>
                {
                    secrets.push(one);
                }
                _ => {
                    unreadable += 1;
                    unreadable_only_here += u32::from(says_only_here(raw));
                }
            }
        }
        secrets.sort_by_cached_key(|one| (phone_permissions::folded(&one.name), one.name.clone()));
        let mut ssh_keys = Vec::new();
        for raw in wire.ssh_keys.unwrap_or_default() {
            match ssh_key(raw, is_shared) {
                Some(one) if ssh_keys.len() < limits::ROWS => ssh_keys.push(one),
                _ => unreadable += 1,
            }
        }
        let mut others = Vec::new();
        for raw in wire.other_computers.unwrap_or_default() {
            match other(raw, &mut unreadable) {
                Some(more) if others.len() + more.len() <= limits::ROWS => others.extend(more),
                _ => unreadable += 1,
            }
        }
        let programs_elsewhere = wire
            .programs_elsewhere
            .map_or_else(Vec::new, |raw| programs_elsewhere(raw, &mut unreadable));
        // Before everything has arrived, a report can stand here for a permission that the vault is about to check itself.
        let (reports, unreadable_reports) = match wire.shown_grants {
            Some(raw) if is_shared && !is_catching_up => reports(raw),
            _ => (Vec::new(), 0),
        };
        Ok(Self {
            is_shared,
            is_catching_up,
            secrets,
            ssh_keys,
            others,
            programs_elsewhere,
            reports,
            shown_grants_incomplete: wire
                .shown_grants_incomplete
                .is_some_and(|raw| raw.get() == "true"),
            unreadable_reports,
            takes_ports: wire.rule_ports.is_some_and(|raw| raw.get() == "true"),
            unreadable,
            unreadable_only_here,
        })
    }

    /// Only the secrets that are kept on this computer alone. Everything else stands on the page from the list of its own vault.
    pub fn only_here(mut self) -> Self {
        self.secrets
            .retain(|one| (self.is_shared && one.only_here) || &*one.kind == "local_program");
        // What another computer keeps isn't changed from here.
        for one in &mut self.secrets {
            (one.row, one.told) = (None, Told::default());
        }
        self.ssh_keys.clear();
        self.others.clear();
        self.reports.clear();
        self.shown_grants_incomplete = false;
        self.unreadable_reports = 0;
        self.unreadable = self.unreadable_only_here;
        self
    }

    /// The secret with this name.
    pub fn secret(&self, name: &str) -> Option<&Secret> {
        self.secrets.iter().find(|one| *one.name == *name)
    }

    /// Whether something in it can't be read, so that nobody knows what it is.
    pub fn has_unreadable(&self) -> bool {
        self.unreadable > 0
            || (self.secrets.iter().map(|one| &one.grants))
                .chain(self.ssh_keys.iter().map(|one| &one.grants))
                .chain(self.others.iter().map(|one| &one.grants))
                .any(|grants| grants.unreadable > 0)
    }

    /// Every permission, with the vault for whose computer it counts and the name of its secret. `own` is this vault.
    pub fn grants<'a>(
        &'a self,
        own: &'a str,
    ) -> impl Iterator<Item = (&'a str, &'a Arc<str>, &'a Grant)> {
        let secrets = (self.secrets.iter())
            .flat_map(move |one| one.grants.rows.iter().map(move |row| (own, &one.name, row)));
        let ssh_keys = (self.ssh_keys.iter())
            .flat_map(move |one| one.grants.rows.iter().map(move |row| (own, &one.id, row)));
        let others = (self.others.iter()).flat_map(|one| {
            (one.grants.rows.iter()).map(move |row| (&*one.computer, &one.name, row))
        });
        secrets.chain(ssh_keys).chain(others)
    }
}

fn text(text: &str) -> Option<Arc<str>> {
    readable(text, limits::TEXT).map(Into::into)
}

/// Something that is only compared and sent back.
fn id(text: String) -> Option<Arc<str>> {
    let is_plain = !text.is_empty() && text.len() <= limits::ID && !text.contains(char::is_control);
    is_plain.then(|| text.into())
}

pub(crate) fn is_name(name: &str) -> bool {
    let first = name.bytes().next();
    first.is_some_and(|b| b.is_ascii_alphanumeric())
        && name.len() <= limits::NAME
        && (name.bytes()).all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

/// Whether a row that can't be read says at least that it's kept on this computer only.
fn says_only_here(raw: &RawValue) -> bool {
    #[derive(Deserialize)]
    struct Wire {
        #[serde(default)]
        this_computer_only: bool,
    }
    object::<Wire>(raw, "a secret").is_ok_and(|wire| wire.this_computer_only)
}

fn secret(raw: &RawValue, is_shared: bool) -> Option<Secret> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        name: String,
        kind: String,
        incarnation: String,
        state: String,
        unusable_reason: Option<String>,
        #[serde(default)]
        this_computer_only: bool,
        // Whatever comes in another form is no reason to lose the row.
        #[serde(borrow)]
        waiting_computers: Option<&'a RawValue>,
        #[serde(borrow)]
        sync: Option<&'a RawValue>,
        #[serde(borrow)]
        sync_conflict: Option<&'a RawValue>,
        #[serde(borrow)]
        grants: Vec<&'a RawValue>,
        #[serde(borrow, default)]
        flow_grants: Vec<&'a RawValue>,
        #[serde(borrow)]
        fleet_grants: Option<Vec<&'a RawValue>>,
    }
    let wire: Wire<'_> = object(raw, "a secret").ok()?;
    if !is_name(&wire.name) || !is_hex(&wire.incarnation, 32) {
        return None;
    }
    let mut grants = Grants::default();
    match (is_shared, wire.fleet_grants) {
        (true, Some(rows)) => grants.read(rows, shared_grant),
        // Without this member nobody can say who may use it.
        (true, None) => grants.unreadable += 1,
        (false, _) => {
            grants.read(wire.grants, older_grant);
            grants.read(wire.flow_grants, automation);
        }
    }
    let versions = wire.sync.and_then(versions);
    let waiting: Vec<String> = (wire.waiting_computers)
        .and_then(|raw| serde_json::from_str(raw.get()).ok())
        .unwrap_or_default();
    Some(Secret {
        used: used(raw, &wire.kind).unwrap_or(Used::Unreadable),
        name: wire.name.into(),
        incarnation: wire.incarnation.into(),
        kind: text(&wire.kind)?,
        broken: (wire.state != "active").then(|| match wire.unusable_reason.as_deref() {
            Some("address_refused") => Broken::AddressRefused,
            Some("other_computer") => Broken::OtherComputer,
            reason => (reason.and_then(text)).map_or(Broken::CantRead, Broken::Because),
        }),
        only_here: wire.this_computer_only,
        waiting: (waiting.into_iter().filter(|id| is_member(id)))
            .map(Into::into)
            .collect(),
        has_unclear_versions: wire.sync.is_some() && versions.is_none(),
        is_in_conflict: wire.sync_conflict.is_some(),
        row: matches!(&*wire.kind, "agent_api_key" | "site_login").then(|| raw.get().into()),
        told: Told::default(),
        versions,
        grants,
    })
}

fn versions(raw: &RawValue) -> Option<Vec<SyncedVersion>> {
    #[derive(Deserialize)]
    struct Wire {
        items: Vec<Item>,
    }
    #[derive(Deserialize)]
    struct Item {
        item_id: String,
        version: i64,
    }
    let wire: Wire = object(raw, "versions").ok()?;
    let mut all: Vec<SyncedVersion> = (wire.items.into_iter())
        .map(|item| SyncedVersion {
            item_id: item.item_id,
            version: item.version,
        })
        .collect();
    all.sort();
    (!all.is_empty()).then_some(all)
}

/// Where a secret is used: in the short form for one place, or in the long one for several.
fn used(raw: &RawValue, kind: &str) -> Option<Used> {
    #[derive(Deserialize)]
    struct Wire {
        host: Option<String>,
        path_prefix: Option<String>,
        port: Option<u16>,
        location: Option<String>,
        rules: Option<Vec<RuleWire>>,
        origin: Option<String>,
        origins: Option<Vec<String>>,
        program: Option<String>,
        targets: Option<Vec<User>>,
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct RuleWire {
        host: String,
        path_prefix: Option<String>,
        port: Option<u16>,
    }
    #[derive(Deserialize)]
    struct User {
        user: String,
    }
    let wire: Wire = object(raw, "where it's used").ok()?;
    match kind {
        "agent_api_key" => {
            let rules = match (wire.host, wire.rules, wire.origin) {
                (Some(host), None, None) => vec![RuleWire {
                    host,
                    path_prefix: wire.path_prefix,
                    port: wire.port,
                }],
                (None, Some(rules), None) => rules,
                _ => return None,
            };
            let to: Vec<Destination> = (rules.into_iter().take(limits::ROWS))
                .map(|rule| destination(rule.host, rule.path_prefix, rule.port))
                .collect::<Option<_>>()?;
            (!to.is_empty()).then_some(Used::Key {
                to,
                place: wire.location.as_deref().and_then(Place::read),
            })
        }
        "site_login" => {
            let origins = match (wire.origin, wire.origins, wire.host) {
                (Some(origin), None, None) => vec![origin],
                (None, Some(origins), None) => origins,
                _ => return None,
            };
            let origins: Vec<Arc<str>> = (origins.iter())
                .map(|one| text(one))
                .collect::<Option<_>>()?;
            (!origins.is_empty()).then_some(Used::Login(origins))
        }
        "local_program" if wire.program.as_deref() == Some("sudo") => {
            let users: Vec<Arc<str>> = (wire.targets?.iter())
                .map(|target| text(&target.user))
                .collect::<Option<_>>()?;
            (!users.is_empty()).then_some(Used::Sudo(users))
        }
        _ => None,
    }
}

fn destination(host: String, path: Option<String>, port: Option<u16>) -> Option<Destination> {
    let rule = Rule {
        host,
        path: path.unwrap_or_default(),
        port,
    };
    let path = match &*rule.path {
        "" => None,
        path => Some(text(path)?),
    };
    Some(Destination {
        address: text(&rule.address())?,
        path,
        any_below: rule.host.strip_prefix("*.").and_then(text),
    })
}

impl Grants {
    fn read(&mut self, rows: Vec<&RawValue>, one: fn(&RawValue) -> Option<Grant>) {
        for raw in rows {
            match one(raw) {
                Some(grant) if self.rows.len() < limits::ROWS => self.rows.push(grant),
                _ => self.unreadable += 1,
            }
        }
    }
}

fn lasts(word: &str) -> Lasts {
    match word {
        "once" => Lasts::Once,
        "hour" => Lasts::Hour,
        "session" => Lasts::Day,
        "permanent" => Lasts::UntilRevoked,
        "version" => Lasts::Version,
        _ => Lasts::Other,
    }
}

fn methods(sent: Option<Vec<String>>) -> Option<Vec<Arc<str>>> {
    let sent = sent.unwrap_or_default();
    if sent.len() > limits::METHODS {
        return None;
    }
    sent.iter().map(|one| text(one)).collect()
}

#[derive(Deserialize)]
struct LocalUse {
    program: String,
    target: Target,
}

#[derive(Deserialize)]
struct Target {
    user: String,
    host: Option<String>,
    port: Option<u16>,
}

/// `None` if it can't be read. A permission for `sudo` must not look like one for anything.
fn program(sent: Option<LocalUse>) -> Option<Option<Program>> {
    let Some(sent) = sent else {
        return Some(None);
    };
    Some(Some(program_target(&sent.program, sent.target)?))
}

fn program_target(program: &str, target: Target) -> Option<Program> {
    let user = text(&target.user)?;
    Some(match (program, target.host) {
        ("sudo", None) => Program::Sudo { user },
        ("ssh", Some(host)) => {
            let rule = Rule {
                host,
                path: String::new(),
                port: target.port.filter(|port| *port != 22),
            };
            Program::Ssh {
                user,
                address: text(&rule.address())?,
            }
        }
        _ => return None,
    })
}

/// A permission as vaults send it that share theirs.
fn shared_grant(raw: &RawValue) -> Option<Grant> {
    #[derive(Deserialize)]
    struct Wire {
        grant_id: String,
        holder: HolderWire,
        duration: String,
        expires_at_ms: Option<Millis>,
        record_digest: Option<String>,
        methods: Option<Vec<String>>,
        #[serde(default)]
        sign_in: bool,
        local_use: Option<LocalUse>,
        last_use_ms: Option<Millis>,
        state: String,
        #[serde(default)]
        removing: bool,
    }
    #[derive(Deserialize)]
    struct HolderWire {
        kind: String,
        agent_id: Option<String>,
        #[serde(default)]
        workers: bool,
        flow_id: Option<String>,
        version: Option<i64>,
    }
    let wire: Wire = object(raw, "a permission").ok()?;
    let holder = wire.holder;
    let holder = match holder.kind.as_str() {
        "agent" => Holder::Fonso {
            id: fonso(holder.agent_id)?,
            workers: holder.workers,
        },
        "flow" => Holder::Automation {
            id: text(&holder.flow_id?)?,
            version: holder.version?,
        },
        _ => Holder::Other,
    };
    let digest = match wire.record_digest {
        None => None,
        Some(digest) if is_hex(&digest, 64) => Some(digest.into()),
        Some(_) => return None,
    };
    Some(Grant {
        covers: None,
        id: id(wire.grant_id)?,
        digest,
        holder,
        lasts: lasts(&wire.duration),
        ends_at: wire.expires_at_ms,
        used_at: wire.last_use_ms,
        methods: methods(wire.methods)?,
        sign_in: wire.sign_in,
        program: program(wire.local_use)?,
        state: match wire.state.as_str() {
            "live" => GrantState::Live,
            "held" => GrantState::Held,
            "removed" => GrantState::Removed,
            "unconfirmed" => GrantState::Unconfirmed,
            _ => GrantState::Other,
        },
        is_removing: wire.removing,
    })
}

/// What other computers say that they allowed, and how many of these reports can't be read.
fn reports(raw: &RawValue) -> (Vec<Report>, u32) {
    let Ok(rows) = object::<Vec<&RawValue>>(raw, "reports of other computers") else {
        return (Vec::new(), 1);
    };
    let mut all = Vec::new();
    let mut unreadable = 0;
    for raw in rows {
        match report(raw) {
            Some(one) if all.len() < limits::ROWS => all.push(one),
            _ => unreadable += 1,
        }
    }
    (all, unreadable)
}

/// Stricter than a permission of this vault: the person decides by nothing else than what stands here, so nothing is guessed.
fn report(raw: &RawValue) -> Option<Report> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        computer: String,
        name: String,
        can_revoke: bool,
        #[serde(borrow)]
        grant: &'a RawValue,
    }
    #[derive(Deserialize)]
    struct More {
        holder: HolderWire,
        methods: Option<Vec<String>>,
    }
    #[derive(Deserialize)]
    struct HolderWire {
        workers: Option<bool>,
        install_id: Option<String>,
    }
    let wire: Wire<'_> = object(raw, "a report").ok()?;
    let more: More = object(wire.grant, "a reported permission").ok()?;
    let mut grant = shared_grant(wire.grant)?;
    let install = match &grant.holder {
        // Without a word about its workers, the sentence about who has it would be a guess.
        Holder::Fonso { id: Some(_), .. } if more.holder.workers.is_some() => None,
        Holder::Automation { .. } => Some(text(&more.holder.install_id?)?),
        Holder::Other => None,
        Holder::Fonso { .. } | Holder::Worker { .. } => return None,
    };
    // An empty list would look like a permission for every method.
    let names_no_method = more.methods.is_some_and(|all| all.is_empty());
    let is_whole = is_member(&wire.computer)
        && is_name(&wire.name)
        && is_hex(&grant.id, 32)
        && grant.state == GrantState::Live
        && !names_no_method;
    // The other computer says nothing about when it was used.
    grant.used_at = None;
    is_whole.then_some(Report {
        computer: wire.computer.into(),
        name: wire.name.into(),
        digest: grant.digest.clone()?,
        grant,
        install,
        can_revoke: wire.can_revoke,
    })
}

/// `Some(None)` if none is named, and `None` if the name can't be one.
fn fonso(sent: Option<String>) -> Option<Option<phone_merge::FonsoId>> {
    match sent {
        None => Some(None),
        Some(sent) => Some(Some(id(sent)?.to_string().into())),
    }
}

/// A permission as older vaults send it.
fn older_grant(raw: &RawValue) -> Option<Grant> {
    #[derive(Deserialize)]
    struct Wire {
        grant_id: String,
        scope: Scope,
        coverage: String,
        duration: String,
        agent_id: Option<String>,
        expires_at_ms: Option<Millis>,
        last_use_ms: Option<Millis>,
        local_use: Option<LocalUse>,
    }
    #[derive(Deserialize)]
    struct Scope {
        kind: String,
    }
    let wire: Wire = object(raw, "a permission").ok()?;
    let fonso = fonso(wire.agent_id)?;
    let workers = match wire.coverage.as_str() {
        "agent_and_workers" => true,
        "scope" => false,
        // A guess would say that one Fonso alone has it.
        _ => return None,
    };
    let holder = match (wire.scope.kind.as_str(), workers) {
        ("head", _) | ("worker", true) => Holder::Fonso { id: fonso, workers },
        ("worker", false) => Holder::Worker { of: fonso },
        _ => Holder::Other,
    };
    Some(Grant {
        covers: None,
        id: id(wire.grant_id)?,
        digest: None,
        holder,
        lasts: lasts(&wire.duration),
        ends_at: wire.expires_at_ms,
        used_at: wire.last_use_ms,
        methods: Vec::new(),
        sign_in: false,
        program: program(wire.local_use)?,
        state: GrantState::Live,
        is_removing: false,
    })
}

/// An automation's permission as older vaults send it.
fn automation(raw: &RawValue) -> Option<Grant> {
    #[derive(Deserialize)]
    struct Wire {
        grant_id: String,
        flow: Flow,
        duration: String,
        methods: Option<Vec<String>>,
        last_use_ms: Option<Millis>,
    }
    #[derive(Deserialize)]
    struct Flow {
        flow_id: String,
        version: i64,
    }
    let wire: Wire = object(raw, "a permission").ok()?;
    Some(Grant {
        covers: None,
        id: id(wire.grant_id)?,
        digest: None,
        holder: Holder::Automation {
            id: text(&wire.flow.flow_id)?,
            version: wire.flow.version,
        },
        lasts: lasts(&wire.duration),
        ends_at: None,
        used_at: wire.last_use_ms,
        methods: methods(wire.methods)?,
        sign_in: false,
        program: None,
        state: GrantState::Live,
        is_removing: false,
    })
}

fn ssh_key(raw: &RawValue, is_shared: bool) -> Option<HeldKey> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        credential_id: String,
        fingerprint: String,
        #[serde(borrow)]
        grants: Vec<&'a RawValue>,
        #[serde(borrow)]
        fleet_grants: Option<Vec<&'a RawValue>>,
    }
    let wire: Wire<'_> = object(raw, "an SSH key").ok()?;
    let mut grants = Grants::default();
    match is_shared {
        true => grants.read(wire.fleet_grants?, shared_grant),
        false => grants.read(wire.grants, older_grant),
    }
    Some(HeldKey {
        id: text(&wire.credential_id)?,
        fingerprint: text(&wire.fingerprint)?,
        grants,
    })
}

fn other(raw: &RawValue, unreadable: &mut u32) -> Option<Vec<Other>> {
    #[derive(Deserialize)]
    struct Wire<'a> {
        computer: String,
        #[serde(borrow)]
        secrets: Vec<&'a RawValue>,
    }
    #[derive(Deserialize)]
    struct Copies<'a> {
        name: String,
        #[serde(borrow)]
        sync: Option<&'a RawValue>,
        #[serde(default)]
        local: bool,
        #[serde(borrow)]
        fleet_grants: Vec<&'a RawValue>,
    }
    let wire: Wire<'_> = object(raw, "another computer").ok()?;
    if !is_member(&wire.computer) {
        return None;
    }
    let computer: Arc<str> = wire.computer.into();
    let mut all = Vec::new();
    for raw in wire.secrets {
        let copies: Option<Copies<'_>> = object(raw, "a secret of another computer").ok();
        let Some(copies) = copies.filter(|copies| is_name(&copies.name)) else {
            *unreadable += 1;
            continue;
        };
        let mut grants = Grants::default();
        grants.read(copies.fleet_grants, shared_grant);
        all.push(Other {
            computer: computer.clone(),
            name: copies.name.into(),
            may_differ: copies.sync.is_none() && !copies.local,
            grants,
        });
    }
    Some(all)
}

fn programs_elsewhere(raw: &RawValue, unreadable: &mut u32) -> Vec<OtherProgram> {
    #[derive(Deserialize)]
    struct Group<'a> {
        computer: String,
        #[serde(borrow)]
        secrets: Vec<&'a RawValue>,
    }
    #[derive(Deserialize)]
    struct Wire {
        name: String,
        kind: String,
        program: String,
        targets: Vec<Target>,
        sync: Option<Box<RawValue>>,
    }
    let Ok(groups) = object::<Vec<&RawValue>>(raw, "passwords of other computers") else {
        *unreadable += 1;
        return Vec::new();
    };
    let mut all = Vec::new();
    for raw in groups {
        let group: Option<Group<'_>> = object(raw, "another computer").ok();
        let Some(group) = group.filter(|group| is_member(&group.computer)) else {
            *unreadable += 1;
            continue;
        };
        let computer: Arc<str> = group.computer.into();
        for raw in group.secrets {
            let one = || {
                let wire: Wire = object(raw, "another computer's password").ok()?;
                if wire.kind != "local_program" || !is_name(&wire.name) {
                    return None;
                }
                let targets = wire.targets.into_iter().take(limits::ROWS);
                let targets = targets.map(|target| program_target(&wire.program, target));
                let targets = targets.collect::<Option<Vec<_>>>()?;
                let versions = wire.sync.as_deref().and_then(versions).filter(|all| {
                    all.iter()
                        .all(|one| is_hex(&one.item_id, 32) && one.version >= 1)
                        && all
                            .windows(2)
                            .all(|pair| pair[0].item_id != pair[1].item_id)
                });
                (!targets.is_empty()).then_some(OtherProgram {
                    computer: computer.clone(),
                    name: wire.name.into(),
                    targets,
                    versions,
                })
            };
            match one() {
                Some(one) if all.len() < limits::ROWS => all.push(one),
                _ => *unreadable += 1,
            }
        }
    }
    let mut counts = BTreeMap::new();
    for row in &all {
        *counts
            .entry((row.computer.clone(), row.name.clone()))
            .or_insert(0_u32) += 1;
    }
    for row in &mut all {
        if counts[&(row.computer.clone(), row.name.clone())] != 1 {
            row.versions = None;
        }
    }
    all
}
