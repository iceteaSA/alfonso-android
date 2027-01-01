//! What a computer says: a list, a frame of its watch, the templates, the details of one automation, and what it has done.

use std::{collections::HashSet, sync::Arc};

use serde_json::{Value, value::RawValue};

use crate::{
    held::{Held, Unreadable, icon, line, moment, outcome, read_decline, read_members, read_row},
    json::{Members, Unexpected},
    limits,
    moments::{read_duration_bounds, read_interval},
    rows::{
        Action, Approval, AsksFor, Began, Decline, Full, Install, InstallState, Maker, Makers,
        ParamKind, PersonaName, Run, TheirWords,
    },
    words::{is_code, prose},
};

/// Automations of one answer.
#[derive(Default)]
pub(crate) struct Sent {
    pub rows: Vec<Held>,
    /// The ids of those that can't be read.
    pub unreadable: Vec<Arc<str>>,
    /// How many more there are of which not even the id can be read.
    pub nameless: u32,
    /// How many were removed there.
    pub removed: Option<u32>,
    pub next: Option<String>,
}

/// Reads the body of `flow.overview`.
pub(crate) fn read_overview(body: &[u8]) -> Result<Sent, Unexpected> {
    overview(&Members::of_answer(body)?)
}

fn overview(from: &Members<'_>) -> Result<Sent, Unexpected> {
    let rows = (from.list("flows"))
        .ok_or_else(|| Unexpected::new("the list `flows` is missing or not a list"))?;
    let mut sent = Sent {
        removed: (from.number("removed_count")).and_then(|count| u32::try_from(count).ok()),
        next: from.text("removed_next_cursor"),
        ..Sent::default()
    };
    sent.rows
        .reserve(rows.len().min(limits::ROWS).saturating_add(1));
    let mut seen = HashSet::new();
    for (index, raw) in rows.iter().enumerate() {
        if index == limits::ROWS {
            sent.nameless += u32::try_from(rows.len() - index).unwrap_or(u32::MAX);
            break;
        }
        match read_row(raw) {
            Ok(row) if seen.insert(row.id.clone()) => sent.rows.push(row),
            // Of two with the same id, nobody could say which one a tap is about.
            Ok(_) | Err(Unreadable { id: None }) => sent.nameless += 1,
            Err(Unreadable { id: Some(id) }) => sent.unreadable.push(id),
        }
    }
    Ok(sent)
}

/// One frame of `flow.overview_watch`.
pub(crate) enum Frame {
    /// The whole list.
    Snapshot {
        digest: Option<Arc<str>>,
        sent: Sent,
    },
    /// What has changed since the frame with the digest `base`.
    Changes {
        base: Option<Arc<str>>,
        digest: Option<Arc<str>>,
        sent: Sent,
        gone: Vec<Arc<str>>,
    },
    /// The list has changed and is too long for a frame.
    Hint,
    /// A word that this version doesn't know.
    Unknown,
}

pub(crate) fn read_frame(body: &[u8]) -> Result<Frame, Unexpected> {
    let from = Members::of_answer(body)?;
    let kind = (from.text("frame")).ok_or_else(|| Unexpected::new("`frame` isn't a text"))?;
    match kind.as_str() {
        "snapshot" => {
            let body = from
                .object("body")
                .ok_or_else(|| Unexpected::new("a snapshot without a body"))?;
            Ok(Frame::Snapshot {
                digest: from.id("digest"),
                sent: overview(&body)?,
            })
        }
        "changes" => {
            let sent = overview(&from)?;
            let gone = (from.list("gone"))
                .ok_or_else(|| Unexpected::new("the list `gone` is missing or not a list"))?;
            let gone: Option<Vec<Arc<str>>> = (gone.into_iter())
                .map(|raw| {
                    serde_json::from_str::<String>(raw.get())
                        .ok()
                        .map(Into::into)
                })
                .collect();
            // What isn't told by its name could be any of those that are held.
            let gone = gone.filter(|_| sent.nameless == 0).ok_or_else(|| {
                Unexpected::new("a change that doesn't say which automation it's about")
            })?;
            Ok(Frame::Changes {
                base: from.id("base"),
                digest: from.id("digest"),
                sent,
                gone,
            })
        }
        "hint" => Ok(Frame::Hint),
        _ => Ok(Frame::Unknown),
    }
}

/// A template as one computer has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Template {
    pub name: Arc<str>,
    pub title: Option<TheirWords>,
    pub purpose: Option<TheirWords>,
    pub icon: Option<Arc<str>>,
    pub version: Option<i64>,
    pub copies: u64,
    pub makers: Makers,
    pub asks_for: Arc<[AsksFor]>,
}

/// Reads the answer to `flow.templates`, with the number of those that can't be read.
pub(crate) fn read_templates(body: &[u8]) -> Result<(Vec<Template>, u32), Unexpected> {
    let from = Members::of_answer(body)?;
    let list = (from.list("templates"))
        .ok_or_else(|| Unexpected::new("the list `templates` is missing or not a list"))?;
    let mut seen = HashSet::new();
    let mut templates = Vec::with_capacity(list.len().min(limits::ROWS));
    let mut unreadable = 0;
    for (index, raw) in list.into_iter().enumerate() {
        let template = (index < limits::ROWS).then_some(raw).and_then(template);
        match template {
            Some(template) if seen.insert(template.name.clone()) => templates.push(template),
            _ => unreadable += 1,
        }
    }
    Ok((templates, unreadable))
}

fn template(raw: &RawValue) -> Option<Template> {
    let from = Members::of(raw)?;
    let params = from.list("params").unwrap_or_default();
    Some(Template {
        name: from.id("name")?,
        title: line(&from, "title", limits::NAME),
        purpose: line(&from, "purpose", limits::TEXT),
        icon: icon(&from),
        version: from.number("version"),
        copies: (from.number("copies")).map_or(0, |count| u64::try_from(count).unwrap_or(0)),
        makers: makers(&from),
        asks_for: (params.into_iter().take(limits::FEW))
            .filter_map(asks_for)
            .collect(),
    })
}

fn makers(from: &Members<'_>) -> Makers {
    let Some(by) = from.object("made_by") else {
        return Makers::NoFonso;
    };
    if by.is_true("agents") {
        return Makers::EveryFonso;
    }
    let titles = by.object("persona_titles");
    let personas = by.list("personas").unwrap_or_default().into_iter();
    let personas: Arc<[PersonaName]> = (personas.take(limits::FEW))
        .filter_map(|raw| {
            let id: String = serde_json::from_str(raw.get()).ok()?;
            let title = (titles.as_ref()).and_then(|titles| line(titles, &id, limits::NAME));
            let id = id.into();
            Some(PersonaName { id, title })
        })
        .collect();
    if personas.is_empty() {
        Makers::NoFonso
    } else {
        Makers::Personas(personas)
    }
}

fn asks_for(raw: &RawValue) -> Option<AsksFor> {
    let from = Members::of(raw)?;
    let title = line(&from, "title", limits::NAME).or_else(|| line(&from, "name", limits::NAME))?;
    let kind = from.text("type").unwrap_or_default();
    let labels = from.object("labels");
    let other = |word: &str| ParamKind::Other {
        word: is_code(word).then(|| word.into()),
    };
    let kind = match kind.as_str() {
        "enum" => {
            let values = from.list("values").unwrap_or_default().into_iter();
            let label = |raw: &RawValue| {
                let value: String = serde_json::from_str(raw.get()).ok()?;
                let label = (labels.as_ref()).and_then(|all| line(all, &value, limits::NAME));
                label.or_else(|| {
                    crate::words::readable(&value, limits::NAME)
                        .map(|value| TheirWords(value.into()))
                })
            };
            ParamKind::Choice(values.take(limits::FEW).filter_map(label).collect())
        }
        "integer" => ParamKind::Number {
            min: from.number("min"),
            max: from.number("max"),
        },
        "timestamp" => ParamKind::Moment {
            within: (from.text("max_ahead")).and_then(|ahead| read_interval(&ahead)),
        },
        "duration" => match from
            .text("min")
            .zip(from.text("max"))
            .and_then(|(min, max)| read_duration_bounds(&min, &max))
        {
            Some((min, max)) => ParamKind::Duration { min, max },
            None => other("duration"),
        },
        word => other(word),
    };
    Some(AsksFor {
        title,
        kind,
        required: !from.is_false("required"),
    })
}

/// The answer to `flow.details`: the row, what only stands here, and why runs failed, by the run's id.
pub(crate) struct ReadDetails {
    pub row: Held,
    pub full: Full,
    pub run_reasons: Vec<(Arc<str>, phone_causes::Reasons)>,
}

/// Reads the answer to `flow.details`.
pub(crate) fn read_details(body: &[u8], id: &Arc<str>) -> Result<ReadDetails, Unexpected> {
    let from = Members::of_answer(body)?;
    if from.id("flow_id").as_ref() != Some(id) {
        return Err(Unexpected::new("the details of another automation"));
    }
    let row = read_members(&from, id).ok_or_else(|| Unexpected::new("`state` isn't a text"))?;
    let mut unreadable = 0;
    let mut few = |name: &str| {
        let all = from.list(name).unwrap_or_default();
        unreadable += u32::try_from(all.len().saturating_sub(limits::FEW)).unwrap_or(u32::MAX);
        all.into_iter().take(limits::FEW)
    };
    let (runs, installs) = (few("runs"), few("installs"));
    let runs = runs.map(run).collect::<Vec<_>>();
    let installs: Vec<Option<Install>> = installs.map(install).collect();
    let broken = runs.iter().filter(|one| one.is_none()).count()
        + installs.iter().filter(|one| one.is_none()).count();
    let manifest = from.object("manifest");
    let words = |name: &str| {
        let text = manifest.as_ref()?.text(name)?;
        prose(&text, limits::PROSE).map(|text| TheirWords(text.into()))
    };
    let mut run_reasons = Vec::new();
    let full = Full {
        changes: words("changes"),
        explanation: words("explanation"),
        runs: runs
            .into_iter()
            .flatten()
            .map(|(run, reasons)| {
                if let Some(reasons) = reasons {
                    run_reasons.push((run.id.clone(), reasons));
                }
                run
            })
            .collect(),
        installs: installs.into_iter().flatten().collect(),
        unreadable: unreadable + u32::try_from(broken).unwrap_or(u32::MAX),
        manifest: laid_out(&from),
    };
    Ok(ReadDetails {
        row,
        full,
        run_reasons,
    })
}

fn laid_out(from: &Members<'_>) -> Option<TheirWords> {
    let crate::json::Member::Value(raw) = from.get("manifest") else {
        return None;
    };
    let value: Option<Value> = serde_json::from_str(raw.get()).ok();
    let text = value.and_then(|value| serde_json::to_string_pretty(&value).ok());
    let text = text.as_deref().unwrap_or(raw.get());
    prose(text, limits::MANIFEST).map(|text| TheirWords(text.into()))
}

fn run(raw: &RawValue) -> Option<(Run, Option<phone_causes::Reasons>)> {
    let from = Members::of(raw)?;
    let run = Run {
        id: from.id("run_id")?,
        began: match from.text("trigger").as_deref() {
            Some("schedule") => Began::Schedule,
            Some("manual") => Began::ByHand,
            _ => line(&from, "trigger", limits::NAME).map_or(Began::NotKnown, Began::Event),
        },
        at: moment(&from, "admitted_at_ms"),
        ended_at: moment(&from, "ended_at_ms"),
        outcome: from.text("outcome").map(|word| outcome(&word)),
        error: line(&from, "error", limits::ERROR),
    };
    let reasons = (run.outcome == Some(crate::rows::Outcome::Failed))
        .then(|| from.reasons())
        .flatten();
    Some((run, reasons))
}

fn install(raw: &RawValue) -> Option<Install> {
    let from = Members::of(raw)?;
    let decline = from.text("reason").map(|reason| read_decline(&reason));
    let state = from.text("state")?;
    Some(Install {
        version: from.number("version")?,
        asked_by: from.id("requested_by").and_then(|by| match &*by {
            "operator" => Some(Maker::You),
            // An install without a Fonso or the person behind it.
            "local" => None,
            id => Some(Maker::Fonso(id.into())),
        }),
        asked_at: moment(&from, "requested_at_ms"),
        approval: from.object("approval").and_then(|by| approval(&by)),
        state: match (state.as_str(), decline) {
            (_, Some(why @ (Decline::KeysRefused | Decline::KeysTooLate))) => {
                InstallState::NotInstalled(why)
            }
            ("pending", _) => InstallState::Pending,
            ("approved", _) => InstallState::Approved,
            ("declined", _) => InstallState::Declined,
            ("expired", _) => InstallState::Expired,
            ("rejected", _) => InstallState::Rejected,
            ("stale", _) => InstallState::Stale,
            (word, _) => InstallState::Other {
                word: is_code(word).then(|| word.into()),
            },
        },
        decided_at: moment(&from, "decided_at_ms"),
    })
}

fn approval(by: &Members<'_>) -> Option<Approval> {
    match by.text("kind")?.as_str() {
        // The person has approved an earlier version, and nobody has asked them about this one.
        "card" | "flow_install" | "catalog_card" if by.has("via") => Some(Approval::EarlierCard {
            from: by.number("from_version"),
        }),
        "card" | "flow_install" | "catalog_card" => Some(Approval::Card),
        "policy" => Some(Approval::Rule(line(by, "rule", limits::NAME))),
        "unknown" => None,
        _ => Some(Approval::Other),
    }
}

/// Whether the answer says that this was done. `changed: false` is as good as `true`: somebody was faster.
pub(crate) fn read_done(body: &[u8], id: &str, action: Action) -> Result<(), Unexpected> {
    let from = Members::of_answer(body)?;
    if from.text("flow_id").as_deref() != Some(id) {
        return Err(Unexpected::new("the answer is about another automation"));
    }
    let state = from.text("state");
    let is_done = match action {
        Action::Pause => state.as_deref() == Some("disabled"),
        Action::Resume => state.as_deref() == Some("enabled"),
        Action::Uninstall => from.is_true("removed"),
    };
    let not_done = || Unexpected::new("the answer doesn't say that it was done");
    is_done.then_some(()).ok_or_else(not_done)
}
