//! Reading `connections.overview`: which connections a computer has.

use std::{collections::HashMap, sync::Arc};

use phone_merge::Millis;
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};

use crate::{
    json::{Member, Members, Unexpected},
    limits,
    rows::{LacksAccess, NeedsAccess, Seen, StartError, State, ToolCounts},
    words::{TheirWords, is_only_an_id},
};

/// What a computer has answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Overview {
    /// Names this answer. A watch begins with it.
    pub digest: Option<Arc<str>>,
    /// The person's own connections, each id once.
    pub connections: Vec<Connection>,
    /// Newest first. These notices belong to the GitHub app, not to an individual plugin connection.
    pub github_ended: Vec<EndedAccount>,
    /// A row can't be read, or an id stands there twice. So a connection that isn't in the list may be there all the same.
    pub is_partial: bool,
}

/// One connection, read once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Connection {
    pub id: Arc<str>,
    pub identity: Arc<Identity>,
    /// The identity in short, for the row on the screen. It's worked out once.
    pub seen: Seen,
    /// The name as it came, for the comparison with others.
    pub raw_name: Arc<str>,
    pub name: TheirWords,
    pub purpose: Option<TheirWords>,
    /// `None` also for one that is only an id.
    pub account: Option<TheirWords>,
    pub state: State,
    pub start_error: Option<StartError>,
    pub problem: Option<TheirWords>,
    pub problem_reasons: Option<phone_causes::Reasons>,
    pub tools: Option<ToolCounts>,
    pub ask_for_access: Option<bool>,
    pub needs_access: Option<NeedsAccess>,
    pub lacks_access: Option<LacksAccess>,
    pub enabled_for: Option<u64>,
}

/// To which server and with which sign-in a connection leads: everything that makes it another one although its id has stayed.
///
/// `connection_id` is all that a change can name, so this is compared before each one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Identity {
    pub app: Arc<str>,
    pub plugin: Option<Arc<str>>,
    credential: Credential,
    /// The credentials that the answer's list of web search services names for this connection, in their order. A connection to such
    /// a service can have its credential only there, so they count when it names none itself.
    links: Vec<Option<Arc<str>>>,
    account: Option<Arc<str>>,
    pub url: Option<Arc<str>>,
    origin: Option<Arc<str>>,
    kind: Option<Arc<str>>,
    /// The short name of a server on the computer itself.
    pub server: Option<Arc<str>>,
    /// The program of that server, as the computer describes it.
    program: [Option<Arc<str>>; 3],
    /// Which credential it is can be said for sure.
    is_certain: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Credential {
    Named(Arc<str>),
    Null,
    Absent,
    Unreadable,
}

impl Identity {
    /// Only the id named by the connection itself counts when linking to a vault row.
    pub(crate) fn named_credential(&self) -> Option<&str> {
        match &self.credential {
            Credential::Named(id) => Some(id),
            _ => None,
        }
    }

    pub(crate) fn credential_is_unreadable(&self) -> bool {
        self.credential == Credential::Unreadable
    }

    /// Whether anything may be changed. Without knowing the sign-in, nobody could say whose mail a rule is about.
    pub(crate) fn is_certain(&self) -> bool {
        self.is_certain
    }

    /// Its server runs on the computer itself.
    pub(crate) fn is_local(&self) -> bool {
        self.kind.as_deref() == Some("local")
    }

    /// The address of a server that the person has added.
    pub(crate) fn site(&self) -> Option<Arc<str>> {
        let is_added = self.origin.as_deref() == Some("added");
        self.url.clone().filter(|_| is_added)
    }

    /// Everything in it, in 16 bytes that a screen can hold.
    fn seen(&self) -> Seen {
        // Whoever adds a member has to put it in here, too. Without it two sign-ins could look like one.
        let Self {
            app,
            plugin,
            credential,
            links,
            account,
            url,
            origin,
            kind,
            server,
            program,
            is_certain,
        } = self;
        let mut all = Marked(Sha256::new());
        all.text(Some(app));
        all.text(plugin.as_ref());
        let (word, name) = match credential {
            Credential::Named(name) => (0, Some(name)),
            Credential::Null => (1, None),
            Credential::Absent => (2, None),
            Credential::Unreadable => (3, None),
        };
        all.number(word);
        all.text(name);
        all.number(links.len() as u64);
        for link in links {
            all.text(link.as_ref());
        }
        for one in [account, url, origin, kind, server]
            .into_iter()
            .chain(program)
        {
            all.text(one.as_ref());
        }
        all.number(u64::from(*is_certain));
        let digest = all.0.finalize();
        Seen(std::array::from_fn(|at| digest[at]))
    }

    /// What tells the plugin from others that have its name.
    pub(crate) fn plugin_or_app(&self) -> &str {
        self.plugin.as_deref().unwrap_or(&self.app)
    }
}

/// A digest of several things, each with its length in front. Otherwise the end of one could be the beginning of the next.
struct Marked(Sha256);

impl Marked {
    fn number(&mut self, number: u64) {
        self.0.update(number.to_le_bytes());
    }

    /// One that isn't there differs from an empty one.
    fn text(&mut self, text: Option<&Arc<str>>) {
        match text {
            Some(text) => {
                self.number(text.len() as u64);
                self.0.update(text.as_bytes());
            }
            None => self.number(u64::MAX),
        }
    }
}

/// Reads an answer to `connections.overview`.
pub(crate) fn read(body: &[u8]) -> Result<Overview, Unexpected> {
    let members = Members::of_answer(body)?;
    let rows = members.rows("connections")?;
    let links = Links::of(&members);
    let mut connections: Vec<Connection> = Vec::with_capacity(rows.len());
    let mut is_partial = false;
    let mut times: HashMap<Arc<str>, u32> = HashMap::new();
    for raw in rows {
        let Some(row) = Members::of(raw) else {
            is_partial = true;
            continue;
        };
        if let Some(id) = row.id("connection_id") {
            *times.entry(id).or_default() += 1;
        }
        match connection(&row, &links) {
            Row::Listed(connection) => connections.push(*connection),
            Row::NotThePersons => {}
            Row::Unreadable => is_partial = true,
        }
    }
    // Of two with one id, nobody could say which one a change is about.
    connections.retain(|one| {
        let is_only_one = times.get(&one.id) == Some(&1);
        is_partial |= !is_only_one;
        is_only_one
    });
    Ok(Overview {
        digest: members.id("digest"),
        github_ended: github_ended(&members),
        connections,
        is_partial,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EndedAccount {
    pub account: TheirWords,
    pub reason: Option<Arc<str>>,
}

fn github_ended(members: &Members<'_>) -> Vec<EndedAccount> {
    let Some(rows) = members
        .object("github_app")
        .and_then(|app| app.rows("ended").ok())
    else {
        return Vec::new();
    };
    rows.into_iter()
        .filter_map(|raw| {
            let row = Members::of(raw)?;
            let account = TheirWords::of(&row.text("account")?, limits::NAME)?;
            let reason = row.text("reason").as_deref().and_then(crate::words::code);
            Some(EndedAccount { account, reason })
        })
        .collect()
}

enum Row {
    Listed(Box<Connection>),
    /// It belongs to the system, is over, or was never set up.
    NotThePersons,
    Unreadable,
}

fn connection(row: &Members<'_>, links: &Links) -> Row {
    let state = match row.text("state").as_deref() {
        // Such a row has no connection behind it: a server is only written down in the settings of the computer.
        Some("not_added" | "revoked") => return Row::NotThePersons,
        Some("active") => State::Active,
        Some("disabled") => State::SwitchedOff,
        Some("auth_required") => State::NeedsSignIn,
        Some("degraded") => State::NotWorking,
        Some("pending") => State::BeingSetUp,
        _ => State::Unknown,
    };
    match row.text("owner").as_deref() {
        Some("direct") => {}
        Some(_) => return Row::NotThePersons,
        None => return Row::Unreadable,
    }
    let read = || {
        let id = row.id("connection_id")?;
        let raw_name = row.id("name")?;
        let account = row.id("account");
        // An account that is there and can't be read could be anybody's.
        let is_account_clear = match row.get("account") {
            Member::Absent | Member::Null => true,
            Member::Unclear => false,
            Member::Value(_) => account.is_some() || row.text("account").is_some(),
        };
        let identity = identity(row, links, &id, account.clone(), is_account_clear)?;
        let words = |name| TheirWords::of(&row.text(name)?, limits::NAME);
        Some(Connection {
            id,
            seen: identity.seen(),
            identity: Arc::new(identity),
            name: TheirWords::of(&raw_name, limits::NAME)?,
            raw_name,
            purpose: words("purpose"),
            account: account
                .filter(|account| !is_only_an_id(account))
                .and_then(|account| TheirWords::of(&account, limits::NAME)),
            state,
            start_error: start_error(row),
            // Only beside the state that it explains.
            problem: (row.object("problem").filter(|_| state == State::NotWorking))
                .and_then(|problem| TheirWords::of(&problem.text("text")?, limits::DESCRIPTION)),
            problem_reasons: (state == State::NotWorking)
                .then(|| row.reasons())
                .flatten(),
            tools: row.object("tools").and_then(|tools| {
                Some(ToolCounts {
                    usable: tools.number("usable")?,
                    waiting: tools.number("held")?,
                })
            }),
            ask_for_access: row.flag("ask_for_access"),
            needs_access: needs_access(row),
            lacks_access: lacks_access(row),
            enabled_for: row.number("enabled_for"),
        })
    };
    read().map_or(Row::Unreadable, |connection| {
        Row::Listed(Box::new(connection))
    })
}

fn identity(
    row: &Members<'_>,
    links: &Links,
    id: &str,
    account: Option<Arc<str>>,
    is_account_clear: bool,
) -> Option<Identity> {
    let credential = match row.get("credential") {
        Member::Absent => Credential::Absent,
        Member::Null => Credential::Null,
        Member::Unclear => Credential::Unreadable,
        Member::Value(_) => row
            .id("credential")
            .map_or(Credential::Unreadable, Credential::Named),
    };
    let its_links = match credential {
        Credential::Null | Credential::Absent => links.of.get(id).cloned().unwrap_or_default(),
        Credential::Named(_) | Credential::Unreadable => Vec::new(),
    };
    let is_certain = match credential {
        Credential::Named(_) => true,
        // "None" is a clear word, and so is the one search service that names a credential for it.
        Credential::Null | Credential::Absent => {
            let is_clear = matches!(credential, Credential::Null) || !links.is_unreadable;
            is_clear && its_links.len() <= 1 && its_links.iter().all(Option::is_some)
        }
        Credential::Unreadable => false,
    };
    Some(Identity {
        app: row.id("app_key")?,
        plugin: row.id("plugin"),
        credential,
        links: its_links,
        account,
        url: row.id("url"),
        origin: row.id("origin"),
        kind: row.id("kind"),
        server: row.id("server"),
        program: ["command", "args", "server_digest"].map(|name| row.raw(name)),
        is_certain: is_certain && is_account_clear,
    })
}

fn start_error(row: &Members<'_>) -> Option<StartError> {
    if !row.has("start_error") {
        return None;
    }
    Some(match row.text("start_error").as_deref() {
        Some("credential_unavailable") => StartError::Credential {
            variable: (row.text("env_var")).and_then(|name| TheirWords::of(&name, limits::NAME)),
        },
        Some("start_failed") => StartError::StartFailed,
        Some("server_disabled") => StartError::SwitchedOff,
        Some("server_not_configured") => StartError::NotConfigured,
        Some("server_changed") => StartError::Changed,
        _ => StartError::Other,
    })
}

fn needs_access(row: &Members<'_>) -> Option<NeedsAccess> {
    let needs = row.object("needs_access")?;
    let what = needs.texts("scopes").unwrap_or_default();
    let what = what
        .iter()
        .filter_map(|one| TheirWords::of(one, limits::NAME));
    Some(NeedsAccess {
        what: what.collect(),
        asked_at: millis(&needs, "asked_at_ms"),
        card: needs.id("card_id"),
    })
}

/// The computer sends two lists, the exact names and the words for them, and both are about the same permissions in the same order.
/// When they aren't, something is missing all the same, and nobody can say what.
fn lacks_access(row: &Members<'_>) -> Option<LacksAccess> {
    if !row.has("missing_scopes") && !row.has("missing_access") {
        return None;
    }
    let nameless = LacksAccess {
        names: Vec::new(),
        and_more: true,
    };
    let (Some(scopes), Some(access)) = (row.texts("missing_scopes"), row.list("missing_access"))
    else {
        return Some(nameless);
    };
    let access: Vec<Option<Members<'_>>> = access.into_iter().map(Members::of).collect();
    let is_same = access.len() == scopes.len()
        && (access.iter().zip(&scopes)).all(|(one, scope)| {
            let its = one.as_ref().and_then(|one| one.text("scope"));
            its.as_ref() == Some(scope)
        });
    if !is_same {
        return Some(nameless);
    }
    if scopes.is_empty() {
        return None;
    }
    let label =
        |one: &Option<Members<'_>>| TheirWords::of(&one.as_ref()?.text("label")?, limits::NAME);
    let names: Vec<TheirWords> = access.iter().filter_map(label).collect();
    Some(LacksAccess {
        and_more: names.len() != scopes.len(),
        names,
    })
}

/// A moment, if it's one that a clock can show.
pub(crate) fn millis(from: &Members<'_>, name: &str) -> Option<Millis> {
    Millis::try_from(from.number(name)?).ok()
}

/// The credentials of the connected web search services, such as Brave or Exa, by their connections. They stand in a list of their
/// own, `search`, and an older computer names the credential of such a connection only there.
struct Links {
    of: HashMap<Arc<str>, Vec<Option<Arc<str>>>>,
    is_unreadable: bool,
}

impl Links {
    fn of(members: &Members<'_>) -> Self {
        let mut links = Self {
            of: HashMap::new(),
            is_unreadable: members.has("search") && members.list("search").is_none(),
        };
        for raw in members.list("search").unwrap_or_default() {
            if !links.take(raw) {
                links.is_unreadable = true;
            }
        }
        links
    }

    fn take(&mut self, raw: &RawValue) -> bool {
        let Some(row) = Members::of(raw) else {
            return false;
        };
        match row.flag("connected") {
            Some(true) => {}
            Some(false) => return true,
            None => return false,
        }
        match row.get("connection_id") {
            Member::Absent | Member::Null => return true,
            Member::Unclear | Member::Value(_) => {}
        }
        let Some(id) = row.id("connection_id") else {
            return false;
        };
        let credential = row.id("credential");
        self.of.entry(id).or_default().push(credential);
        true
    }
}
