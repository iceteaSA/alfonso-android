//! Reads what a computer says about its programs.

use std::{fmt, sync::Arc};

use serde_json::{Map, Value};

use crate::{
    limits,
    names::Program,
    show::{Bar, Broken, DownloadConnection, FailedWhy, InstallKind, Refusal, TheirWords},
};

/// Why an answer can't be read.
///
/// Its text never quotes the answer, so it can go to a log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unexpected(&'static str);

impl fmt::Display for Unexpected {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "not an answer about programs: {}", self.0)
    }
}

impl std::error::Error for Unexpected {}

/// How a program stands on a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Missing,
    Found,
    /// There is a copy, and it doesn't work with CortexKit or doesn't even start.
    Broken {
        /// The computer's settings name this very copy. Another one wouldn't be used then, and the computer refuses to
        /// install it.
        is_in_settings: bool,
    },
    Installing(Bar),
    Ready,
    /// The last install has failed.
    Failed(FailedWhy),
    /// A word of a later version.
    Strange,
}

/// A path is compared to catch a changed copy, but never shown or logged.
#[derive(Clone, PartialEq, Eq)]
struct PersonalPath(Arc<str>);

impl fmt::Debug for PersonalPath {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("PersonalPath")
    }
}

/// What a tap would consent to, including the identity of the copy the question describes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Target {
    pub kind: InstallKind,
    pub size: Option<u64>,
    path: Option<PersonalPath>,
}

impl Target {
    pub fn broken(&self) -> Option<&Broken> {
        match &self.kind {
            InstallKind::Beside(broken) | InstallKind::BesideOpenCode1(broken) => Some(broken),
            _ => None,
        }
    }
}

/// What a computer says about one program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Heard {
    pub state: State,
    pub switched_off: bool,
    /// Whether the computer has a version that it can install. Older ones don't say it.
    pub can_install: Option<bool>,
    pub reason: Option<TheirWords>,
    pub reasons: Option<phone_causes::Reasons>,
    pub is_personal: bool,
    pub target: Target,
    /// The sign-ins that need the program, by the computer's names for them.
    pub sign_ins: Vec<Arc<str>>,
}

/// The answer to `harness.status`.
pub(crate) fn read_status(body: &[u8]) -> Result<Vec<(Program, Heard)>, Unexpected> {
    let answer = object(body)?;
    let Some(Value::Array(rows)) = answer.get("harnesses") else {
        return Err(Unexpected("no list `harnesses`"));
    };
    let mut programs: Vec<(Program, Heard)> = Vec::new();
    for row in rows.iter().take(limits::PROGRAMS) {
        // One that can't be read says nothing about the others.
        let Some((program, heard)) = row.as_object().and_then(read_row) else {
            continue;
        };
        if programs.iter().all(|(one, _)| *one != program) {
            programs.push((program, heard));
        }
    }
    Ok(programs)
}

/// The answer to `harness.install`: how the program stands now.
pub(crate) fn read_installed(body: &[u8], asked: &Program) -> Result<Heard, Unexpected> {
    let answer = object(body)?;
    match read_row(&answer) {
        Some((program, heard)) if program == *asked => Ok(heard),
        Some(_) => Err(Unexpected("about another program")),
        None => Err(Unexpected("no program with a state")),
    }
}

/// The object of an answer, which may be bare or stand inside `{"result": ...}`.
fn object(body: &[u8]) -> Result<Map<String, Value>, Unexpected> {
    if body.len() > limits::ANSWER {
        return Err(Unexpected("too long"));
    }
    let Ok(Value::Object(mut answer)) = serde_json::from_slice(body) else {
        return Err(Unexpected("not an object"));
    };
    match answer.remove("result") {
        None => Ok(answer),
        Some(Value::Object(result)) => Ok(result),
        Some(_) => Err(Unexpected("`result` isn't an object")),
    }
}

fn read_row(row: &Map<String, Value>) -> Option<(Program, Heard)> {
    let program = Program::named(name(row, "harness")?);
    let reason = row
        .get("reason")
        .and_then(Value::as_str)
        .and_then(TheirWords::of);
    let version = name(row, "version").map(Arc::from);
    let source = name(row, "source");
    let path = row
        .get("path")
        .and_then(Value::as_str)
        .filter(|path| !path.is_empty());
    let path = path.filter(|_| source == Some("person"));
    let broken = || State::Broken {
        is_in_settings: source == Some("config"),
    };
    let state = match name(row, "state")? {
        "not_installed" if path.is_some() => State::Found,
        "not_installed" => State::Missing,
        "needs_update" => broken(),
        "installing" => State::Installing(bar(row)),
        "ready" => State::Ready,
        "failed" => match name(row, "reason_code") {
            // Nobody has tried to install anything here: a copy was found, and it doesn't start.
            Some("doesnt_start") => broken(),
            code => State::Failed(failed(code, row)),
        },
        _ => State::Strange,
    };
    let known_broken = name(row, "label") == Some("known_broken");
    let kind = match state {
        State::Found => InstallKind::SetUp { version },
        State::Broken { .. } => beside(
            &program,
            Broken {
                version,
                reason: reason.clone(),
            },
        ),
        State::Installing(_) | State::Ready | State::Failed(_) if path.is_some() => {
            if known_broken {
                beside(
                    &program,
                    Broken {
                        version,
                        reason: None,
                    },
                )
            } else if matches!(program, Program::Pi | Program::OpenCode) {
                InstallKind::SetUp { version }
            } else {
                InstallKind::Install
            }
        }
        _ => InstallKind::Install,
    };
    let sign_ins = row.get("sign_ins").and_then(Value::as_array);
    let sign_ins = (sign_ins.into_iter().flatten())
        .filter_map(Value::as_str)
        .take(limits::SIGN_INS)
        .map(Into::into)
        .collect();
    let heard = Heard {
        state,
        switched_off: row.get("switched_off").and_then(Value::as_bool) == Some(true),
        can_install: row.get("can_install").and_then(Value::as_bool),
        reason,
        reasons: row.get("causes").and_then(phone_causes::Reasons::in_list),
        is_personal: source == Some("person"),
        target: Target {
            kind,
            size: count(row, "download_bytes"),
            path: path.map(|path| PersonalPath(path.into())),
        },
        sign_ins,
    };
    Some((program, heard))
}

fn beside(program: &Program, broken: Broken) -> InstallKind {
    let major = broken
        .version
        .as_deref()
        .and_then(|version| version.split('.').next());
    if *program == Program::OpenCode && major == Some("1") {
        InstallKind::BesideOpenCode1(broken)
    } else {
        InstallKind::Beside(broken)
    }
}

fn name<'a>(row: &'a Map<String, Value>, member: &str) -> Option<&'a str> {
    let name = row.get(member)?.as_str()?;
    (!name.is_empty() && name.len() <= limits::NAME).then_some(name)
}

/// A number of bytes. None at all is as good as no word about it.
fn count(row: &Map<String, Value>, member: &str) -> Option<u64> {
    row.get(member)?.as_u64().filter(|bytes| *bytes > 0)
}

/// How far a download is. Only `total_bytes` is its whole length: `download_bytes` is what the list of versions says, and
/// what is really sent can be longer.
fn bar(row: &Map<String, Value>) -> Bar {
    match (count(row, "received_bytes"), count(row, "total_bytes")) {
        (None, _) => Bar::Starting,
        (Some(received), Some(total)) if received >= total => Bar::Checking,
        (Some(received), total) => Bar::Loading { received, total },
    }
}

fn failed(code: Option<&str>, row: &Map<String, Value>) -> FailedWhy {
    match code {
        Some("download_failed") => {
            connection(name(row, "connection")).map_or(FailedWhy::Download, FailedWhy::Connection)
        }
        Some("took_too_long") => FailedWhy::TookTooLong,
        Some("checksum_mismatch") => FailedWhy::WrongFile,
        Some("disk_full") => FailedWhy::DiskFull,
        Some("unsafe_path") => FailedWhy::UnsafePath,
        Some("internal") => FailedWhy::Internal,
        None if !row.contains_key("reason_code") => row
            .get("reason")
            .and_then(Value::as_str)
            .and_then(TheirWords::sentence)
            .map_or(FailedWhy::Other, FailedWhy::Message),
        _ => FailedWhy::Other,
    }
}

fn connection(code: Option<&str>) -> Option<DownloadConnection> {
    Some(match code? {
        "proxy_unreachable" => DownloadConnection::ProxyUnreachable,
        "proxy_refused" => DownloadConnection::ProxyRefused,
        "proxy_wants_sign_in" => DownloadConnection::ProxyWantsSignIn,
        "tls_untrusted" => DownloadConnection::TlsUntrusted,
        "tls_expired" => DownloadConnection::TlsExpired,
        "tls_wrong_host" => DownloadConnection::TlsWrongHost,
        _ => return None,
    })
}

/// What the code of a refused install means. `message` is the computer's own reason.
pub(crate) fn refusal(code: &str, message: Option<&str>, detail: Option<&[u8]>) -> Refusal {
    let detail = detail.and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok());
    let reason = detail
        .as_ref()
        .and_then(|it| it.get("reason"))
        .and_then(Value::as_str);
    match (code, reason) {
        ("busy", Some("already_asking")) => return Refusal::AlreadyAsking,
        ("busy", Some("too_many_questions")) => return Refusal::TooManyQuestions,
        ("operator_presence_unavailable", Some("not_answered_in_time")) => {
            return Refusal::NobodyAnswered;
        }
        _ => {}
    }
    match code {
        "no_list" => Refusal::NoList,
        "list_expired" | "clock_wrong" => message
            .and_then(TheirWords::sentence)
            .map_or(Refusal::Other, Refusal::Message),
        "not_listed" => Refusal::NotListed,
        "busy" => Refusal::Busy,
        "update_required" => Refusal::UpdateRequired,
        "unsupported_platform" => Refusal::UnsupportedPlatform,
        "harness_broken" => Refusal::NamedInSettings {
            reason: message.and_then(TheirWords::of),
        },
        "list_damaged" => Refusal::ListDamaged,
        "install_state_damaged" => Refusal::StateDamaged,
        "unsafe_path" => Refusal::UnsafePath,
        "unsupported_harness" => Refusal::NotManaged,
        "harness_not_installed" => Refusal::NotInstalled,
        "invalid_params" => Refusal::Invalid,
        // The first two are the words of the computer's own service, which this module passes on as they are.
        "operator_declined"
        | "operator_presence_unavailable"
        | "operator_confirmation_declined" => Refusal::NotVerified,
        _ => Refusal::Other,
    }
}

/// The computer doesn't let a phone call this.
pub(crate) const NOT_FOR_PHONES: &str = "caller_forbidden";
