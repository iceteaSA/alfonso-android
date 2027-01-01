//! The questions to the services, and their answers, each read once.

use std::sync::Arc;

use phone_causes::Reasons;
use serde_json::{Value, json, value::RawValue};

use crate::{
    events::Address,
    json::{Member, Members, Name, Unexpected},
    rows::{
        Breakdown, Cause, Dropped, Fate, OtherModel, Part, PartRow, Progress, Rebuilt, RebuiltFor,
        Share, StepKey, StepRow, Stretch, Summary, SummaryStands, Tokens, Verdict, WindowFrom,
    },
};

/// Which runner a session is recorded with, at Fonsos and Projects.
pub(crate) const FIND_RUNNER: &str = "agent.session_for_harness";
/// The live feed of the steps, at the Spending Tracker.
pub(crate) const FEED: &str = "usage.steps.read";
/// Says that the feed has something new.
pub(crate) const FEED_WATCH: &str = "usage.steps.subscribe";
/// The older steps. They reach further back than the feed.
pub(crate) const HISTORY: &str = "usage.cache.steps";
/// A snapshot of the steps of one chat, with a matching live position.
pub(crate) const SNAPSHOT: &str = "usage.steps.context";
/// The sections of a chat's data, at Magic Context.
pub(crate) const SECTION: &str = "session_data.read";
/// Says that something about a chat has changed at Magic Context.
pub(crate) const CONTEXT_WATCH: &str = "context.watch";
/// Why Magic Context has rebuilt a history.
pub(crate) const WHY: &str = "context.cache_why";

/// How many steps one page of the feed brings.
const PAGE: u32 = 200;

/// The first reading of the older steps brings so many, the newest ones. It's what the service gives without being told a number.
pub(crate) const NEWEST: usize = 200;

/// How many steps one page brings on the way back to the first one.
pub(crate) const EARLIER: usize = 500;

/// The most views that Magic Context explains in one answer.
pub(crate) const VIEWS: usize = 100;

/// Larger numbers aren't exact in every program that an answer passes on its way.
const LARGEST_VIEW: u64 = (1 << 53) - 1;

/* ------------------------------------------------------------- the questions */

/// The chat, as Fonsos and Projects and the Spending Tracker name it. Both refuse a member that they don't know.
pub(crate) fn chat(at: &Address) -> Value {
    json!({"harness": &*at.harness, "session": &*at.session})
}

/// The chat as Magic Context names it.
fn session(at: &Address, runner: &str) -> Value {
    json!({"runner": runner, "harness": &*at.harness, "session": &*at.session})
}

/// What came before the step with this number. The service refuses it together with `after_cursor`.
pub(crate) fn earlier(at: &Address, before: ListNumber) -> Value {
    let mut params = chat(at);
    params["before_cursor"] = before.0.into();
    params["limit"] = EARLIER.into();
    params
}

pub(crate) fn earlier_snapshot(at: &Address, before: &str) -> Value {
    let mut params = chat(at);
    params["before"] = before.into();
    params["limit"] = EARLIER.into();
    params
}

pub(crate) fn feed(at: &Address, after: Option<&str>) -> Value {
    let mut params = chat(at);
    params["limit"] = PAGE.into();
    if let Some(after) = after {
        params["after"] = after.into();
    }
    params
}

pub(crate) fn breakdown(at: &Address, runner: &str, version: Option<&str>) -> Value {
    let mut params = json!({"section": "token_breakdown", "session": session(at, runner)});
    if let Some(version) = version {
        params["if_version"] = version.into();
    }
    params
}

pub(crate) fn summarizer(at: &Address, runner: &str) -> Value {
    json!({"section": "summarizer", "session": session(at, runner)})
}

pub(crate) fn context_watch(at: &Address, runner: &str) -> Value {
    json!({"sessions": [session(at, runner)]})
}

pub(crate) fn why(at: &Address, runner: &str, views: &[u64]) -> Value {
    json!({"session": session(at, runner), "views": views})
}

/* ------------------------------------------------------------- the runner */

/// By whom a session is run. When its data lie on another computer, this one can't say it.
pub(crate) fn runner(body: &[u8]) -> Result<Option<Arc<str>>, Unexpected> {
    let answer = Members::of_answer(body)?;
    if !matches!(answer.get("heldOn"), Member::Absent) {
        return Ok(None);
    }
    Ok(answer.text("runner").map(Into::into))
}

/* ------------------------------------------------------------- the steps */

/// Which place a step has in the list of the older steps. The list is read further back from there.
///
/// It isn't the cursor of the feed, though the service calls both `cursor`. It belongs to one chat at one computer, and after
/// the service's store was made anew the same number can be that of another step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ListNumber(u64);

/// Where a page of older steps can begin. Each operation understands only its own kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Back {
    Number(ListNumber),
    Text(Arc<str>),
}

/// One step as it came.
#[derive(Clone, Debug)]
pub(crate) struct Step {
    pub row: StepRow,
    /// The view of the history that Magic Context can explain, if this step has lost cache because of it.
    pub view: Option<u64>,
    /// All that was sent.
    pub prompt: Option<Tokens>,
    /// Only a step from the list of the older ones has it.
    pub number: Option<ListNumber>,
}

/// What a computer has sent as a step.
#[derive(Debug)]
pub(crate) enum Sent {
    Step(Box<Step>),
    /// It belongs to another chat.
    Foreign,
    /// It can't be shown. It's counted under its id, or under its text if it has none.
    Unreadable(Arc<str>),
}

/// One page of the feed, its oldest step first.
#[derive(Debug)]
pub(crate) struct FeedPage {
    pub steps: Vec<Sent>,
    /// Where the next page begins, if there is one.
    pub next: Option<Arc<str>>,
    /// How far the whole feed goes.
    pub through: Arc<str>,
}

/// A page of the older steps, its oldest one first. It has every step of the chat between its oldest and its newest one.
#[derive(Debug)]
pub(crate) struct History {
    pub steps: Vec<Sent>,
    /// The place before this page, even if its oldest step can't be read.
    pub before: Option<Back>,
    /// There are more before them.
    pub has_earlier: bool,
    pub undated: u64,
}

#[derive(Debug)]
pub(crate) struct Snapshot {
    pub history: History,
    pub through: Arc<str>,
    pub latest_prompt: Option<LatestPrompt>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct LatestPrompt {
    pub at: i64,
    pub tokens: Tokens,
}

pub(crate) fn feed_page(body: &[u8], at: &Address) -> Result<FeedPage, Unexpected> {
    let answer = Members::of_answer(body)?;
    Ok(FeedPage {
        steps: (list(&answer, "rows")?.into_iter())
            .map(|raw| sent_step(Members::of(raw).as_ref(), raw, at))
            .collect(),
        next: match answer.get("next") {
            Member::Absent => None,
            // Without it, nobody could say whether this is the last page.
            _ => Some(cursor(&answer, "next")?),
        },
        through: cursor(&answer, "through")?,
    })
}

/// Reads a page of the older steps. One with `full` steps has others before it, if it doesn't say so itself.
pub(crate) fn history(body: &[u8], at: &Address, full: usize) -> Result<History, Unexpected> {
    let answer = Members::of_answer(body)?;
    let mut oldest = None;
    let mut steps = Vec::new();
    for raw in list(&answer, "steps")? {
        let from = Members::of(raw);
        let number = from.as_ref().and_then(|from| from.count("cursor"));
        let number = number.map(ListNumber);
        oldest = oldest.or(number);
        let mut sent = sent_step(from.as_ref(), raw, at);
        if let Sent::Step(step) = &mut sent {
            step.number = number;
        }
        steps.push(sent);
    }
    Ok(History {
        has_earlier: (answer.read("earlier_steps")).unwrap_or(steps.len() >= full),
        undated: answer.count("undated_steps").unwrap_or(0),
        before: oldest.map(Back::Number),
        steps,
    })
}

pub(crate) fn snapshot(body: &[u8], at: &Address) -> Result<Snapshot, Unexpected> {
    let answer = Members::of_answer(body)?;
    let (history, latest_prompt) = snapshot_parts(&answer, at)?;
    Ok(Snapshot {
        history,
        latest_prompt,
        through: cursor(&answer, "through")?,
    })
}

pub(crate) fn snapshot_earlier(
    body: &[u8],
    at: &Address,
) -> Result<(History, Option<LatestPrompt>), Unexpected> {
    snapshot_parts(&Members::of_answer(body)?, at)
}

fn snapshot_parts(
    answer: &Members<'_>,
    at: &Address,
) -> Result<(History, Option<LatestPrompt>), Unexpected> {
    if answer
        .text("harness")
        .is_some_and(|harness| harness != at.harness.as_ref())
        || answer
            .text("session")
            .is_some_and(|session| session != at.session.as_ref())
    {
        return Err(Unexpected::new("an answer for another chat"));
    }
    let steps = list(answer, "steps")?
        .into_iter()
        .map(|raw| sent_step(Members::of(raw).as_ref(), raw, at))
        .collect();
    let latest_prompt = answer.object("latest_prompt").and_then(|prompt| {
        let tokens = prompt_tokens(&prompt).filter(|tokens| tokens.count > 0)?;
        Some(LatestPrompt {
            at: prompt.moment("occurred_at_ms")?,
            tokens,
        })
    });
    Ok((
        History {
            steps,
            before: answer.text("next").map(|next| Back::Text(next.into())),
            has_earlier: answer
                .read("earlier_steps")
                .ok_or_else(|| Unexpected::missing("earlier_steps"))?,
            undated: answer.count("undated_steps").unwrap_or(0),
        },
        latest_prompt,
    ))
}

/// How far the feed goes, by its notice.
pub(crate) fn notice(body: &[u8]) -> Result<Arc<str>, Unexpected> {
    cursor(&Members::of_answer(body)?, "through")
}

fn cursor(from: &Members<'_>, name: &str) -> Result<Arc<str>, Unexpected> {
    (from.text(name))
        .map(Into::into)
        .ok_or_else(|| Unexpected::missing(name))
}

fn list<'a>(from: &Members<'a>, name: &str) -> Result<Vec<&'a RawValue>, Unexpected> {
    (from.list(name)).ok_or_else(|| Unexpected::missing(name))
}

fn sent_step(from: Option<&Members<'_>>, raw: &RawValue, at: &Address) -> Sent {
    let Some(from) = from else {
        return Sent::Unreadable(raw.get().into());
    };
    // Only a row of the feed names its chat. The older ones stand in an answer about one.
    let is_ours = |name: &str, ours: &str| from.text(name).is_none_or(|its| its == ours);
    if !is_ours("harness", &at.harness) || !is_ours("session", &at.session) {
        return Sent::Foreign;
    }
    match step(from) {
        Some(step) => Sent::Step(Box::new(step)),
        None => Sent::Unreadable(from.text("step_ref").map_or(raw.get().into(), Into::into)),
    }
}

/// `None` without what it's known by, its time or its verdict.
fn step(from: &Members<'_>) -> Option<Step> {
    let verdict = match &*from.text("verdict")? {
        "cold_start" => Verdict::ColdStart,
        "stable" => Verdict::Stable,
        "warning" => Verdict::Warning,
        "bust" => Verdict::Bust,
        "full_bust" => Verdict::FullBust,
        "unknown" => Verdict::Unknown,
        other => Verdict::Other(other.into()),
    };
    let estimated: Vec<Name<'_>> = from.read("estimated").unwrap_or_default();
    let is_estimated =
        |names: &[&str]| (estimated.iter()).any(|Name(name)| names.contains(&name.as_ref()));
    let count = |name: &str, made_of: &[&str]| {
        Some(Tokens {
            count: from.count(name)?,
            is_estimate: is_estimated(made_of),
        })
    };
    const WRITTEN: [&str; 3] = ["cache_write", "cache_write_5m", "cache_write_1h"];
    let cause = (from.text("cause")).filter(|_| verdict.has_lost_cache());
    let cause = cause.map(|cause| match &*cause {
        "account_or_model_changed" => Cause::AccountOrModel,
        "cache_expired" => Cause::Expired,
        "tools_or_system_changed" => Cause::ToolsOrInstructions,
        "view_changed" => Cause::HistoryRebuilt,
        "signed_floor_moved" => Cause::SavedReasoning,
        "unexplained" => Cause::Unexplained,
        other => Cause::Other(other.into()),
    });
    let view = from.count("view_version").filter(|view| {
        // Magic Context can only explain what it has done itself.
        cause == Some(Cause::HistoryRebuilt) && *view <= LARGEST_VIEW
    });
    Some(Step {
        view,
        prompt: count("prompt", &SENT),
        number: None,
        row: StepRow {
            key: StepKey(from.text("step_ref")?.into()),
            at: from.moment("occurred_at_ms")?,
            is_bust: verdict.is_bust(),
            verdict,
            kept: from.fraction("retention").filter(|kept| *kept >= 0.0),
            read: count("cache_read", &["cache_read"]),
            wrote: count("cache_write", &WRITTEN),
            new: count("input", &["input"]),
            out: count("output", &["output"]),
            is_estimated_from_the_answer: is_estimated(&["output", "reasoning"]),
            is_estimated_from_the_request: is_estimated(&SENT),
            prompt_got_smaller: from.is_true("prompt_dropped"),
            cause,
            rebuilt: None,
        },
    })
}

const SENT: [&str; 5] = [
    "input",
    "cache_read",
    "cache_write",
    "cache_write_5m",
    "cache_write_1h",
];

fn prompt_tokens(from: &Members<'_>) -> Option<Tokens> {
    let estimated: Vec<Name<'_>> = from.read("estimated").unwrap_or_default();
    Some(Tokens {
        count: from.count("prompt")?,
        is_estimate: estimated
            .iter()
            .any(|Name(name)| SENT.contains(&name.as_ref())),
    })
}

/* ------------------------------------------------------------- what fills the context */

/// An answer about what fills the context.
#[derive(Debug)]
pub(crate) enum Filling {
    /// What is held is still right.
    Unchanged,
    New {
        version: Option<Arc<str>>,
        /// `None` if Magic Context doesn't manage the chat, with the total if it names one all the same.
        what: Result<Breakdown, Option<Tokens>>,
    },
}

pub(crate) fn filling(body: &[u8]) -> Result<Filling, Unexpected> {
    let answer = Members::of_answer(body)?;
    if answer.text("state").as_deref() == Some("unchanged") {
        return Ok(Filling::Unchanged);
    }
    let row = (answer.object("row")).ok_or_else(|| Unexpected::missing("row"))?;
    let managed = row.object("managed").and_then(|managed| {
        let is_managed: Option<bool> = managed.read("value");
        is_managed
    });
    let is_managed = managed.ok_or_else(|| Unexpected::missing("managed"))?;
    let total = row.object("total").and_then(|total| {
        Some(Tokens {
            count: total.count("tokens")?,
            // A total of which nobody says where it's from isn't known to be the provider's.
            is_estimate: total.text("source").as_deref() != Some("provider"),
        })
    });
    let what = if is_managed {
        Ok(measured(&row, total)?)
    } else {
        Err(total)
    };
    Ok(Filling::New {
        version: answer.text("version").map(Into::into),
        what,
    })
}

fn measured(row: &Members<'_>, total: Option<Tokens>) -> Result<Breakdown, Unexpected> {
    let parts = row
        .list("parts")
        .ok_or_else(|| Unexpected::missing("parts"))?;
    let parts: Vec<PartRow> = (parts.into_iter())
        .map(|raw| {
            let from = Members::of(raw)?;
            Some(PartRow {
                part: part(&from.text("part")?),
                tokens: from.count("tokens").map(|count| Tokens {
                    count,
                    is_estimate: from.is_true("estimate"),
                }),
                things: from.count("count").filter(|count| *count > 0),
            })
        })
        .collect::<Option<_>>()
        // Without one of them, the others would look like all there is.
        .ok_or_else(|| Unexpected::new("a part can't be read"))?;
    let window = row.object("context_window");
    let size = (window.as_ref())
        .and_then(|window| window.count("tokens"))
        .filter(|size| *size > 0);
    let is_estimate = |tokens: Option<Tokens>| tokens.is_some_and(|tokens| tokens.is_estimate);
    let has_estimated_part = parts.iter().any(|part| is_estimate(part.tokens));
    let has_estimates = is_estimate(total) || has_estimated_part;
    // It's the total less the parts, so it's as uncertain as the most uncertain of them.
    let rest = row.count("unattributed").filter(|rest| *rest > 0);
    let rest = rest.map(|count| Tokens {
        count,
        is_estimate: has_estimated_part || total.is_none_or(|total| total.is_estimate),
    });
    Ok(Breakdown {
        stretches: stretches(&parts, rest, total, size),
        used: total.zip(size).map(|(total, size)| Share {
            part: total.count as f64 / size as f64,
            is_estimate: total.is_estimate,
        }),
        is_past_the_window: (total.zip(size)).is_some_and(|(total, size)| total.count > size),
        window: size,
        window_from: (window.filter(|_| size.is_some()))
            .and_then(|window| window.text("source"))
            .and_then(|source| match &*source {
                "usage" => None,
                "overflow" => Some(WindowFrom::RefusedRequest),
                other => Some(WindowFrom::Other(other.into())),
            }),
        rest,
        measured_at: (row.object("as_of")).and_then(|as_of| as_of.moment("at_ms")),
        has_estimates,
        total,
        parts,
    })
}

/// The parts of a context as one bar.
///
/// Its whole is the window, or all that is in the context if that is more or if nobody knows the window. A part that wasn't counted
/// has no place in it.
fn stretches(
    parts: &[PartRow],
    rest: Option<Tokens>,
    total: Option<Tokens>,
    window: Option<u64>,
) -> Vec<Stretch> {
    let parts = parts.iter().filter_map(|part| {
        let tokens = part.tokens.filter(|tokens| tokens.count > 0)?;
        Some((Some(part.part.clone()), tokens.count))
    });
    let rest = rest.map_or(0, |rest| rest.count);
    let counted: Vec<_> = parts.chain([(None, rest)]).collect();
    let filled: u128 = counted.iter().map(|(_, count)| u128::from(*count)).sum();
    let total = total.map_or(0, |total| total.count);
    let whole = filled
        .max(total.into())
        .max(window.unwrap_or(0).into())
        .max(1);
    let counted = counted.into_iter();
    counted
        .map(|(part, count)| Stretch {
            part,
            share: count as f64 / whole as f64,
        })
        .collect()
}

fn part(name: &str) -> Part {
    match name {
        "system_prompt" => Part::SystemPrompt,
        "tool_definitions" => Part::ToolDefinitions,
        "memory" => Part::Memory,
        "project_docs" => Part::ProjectDocs,
        "user_profile" => Part::UserProfile,
        "history_summaries" => Part::Summaries,
        "history_raw" => Part::RecentMessages,
        "tool_calls_results" => Part::ToolCalls,
        "reasoning" => Part::Reasoning,
        "last_user_message" => Part::LastMessage,
        "user_messages" => Part::YourMessages,
        "notices" => Part::Notices,
        "notes" => Part::RunnerNotes,
        other => Part::Other(other.into()),
    }
}

/* ------------------------------------------------------------- the summary */

/// The summary under way. `None` if there is nothing to say of one.
pub(crate) fn summary(body: &[u8]) -> Result<Option<Summary>, Unexpected> {
    let answer = Members::of_answer(body)?;
    let row = (answer.object("row")).ok_or_else(|| Unexpected::missing("row"))?;
    let Some(from) = row.object("summarizer") else {
        return Ok(None);
    };
    let state = (from.text("state")).ok_or_else(|| Unexpected::missing("state"))?;
    let run = from.object("wrapup");
    let ended = run.as_ref().and_then(|run| run.text("ended"));
    // One that has ended says nothing of what Magic Context does on its own afterwards.
    let is_idle = &*state == "idle";
    let run = run.filter(|_| ended.is_some() == is_idle);
    let moment = |name: &str| run.as_ref().and_then(|run| run.moment(name));
    let count = |name: &str| run.as_ref().and_then(|run| run.count(name));
    let next_try = from.moment("until_ms");
    let cause = from.object("cause");
    let code = cause.as_ref().and_then(|cause| cause.text("code"));
    let message = if matches!(&*state, "waiting" | "paused") {
        cause
            .as_ref()
            .and_then(|cause| cause.text("message"))
            .filter(|text| is_summary_message(text))
    } else {
        None
    };
    let reasons = if matches!(&*state, "waiting" | "paused") {
        cause
            .as_ref()
            .and_then(|cause| cause.read::<Value>("causes"))
            .as_ref()
            .and_then(Reasons::in_list)
    } else {
        None
    };
    let stands = match (&*state, ended.as_deref()) {
        ("running", _) => SummaryStands::Running,
        // It goes before whatever it waits for: nothing goes on before the person has done something.
        ("waiting" | "paused", _) if code.as_deref() == Some("no_model") => SummaryStands::NoModel,
        ("waiting", _) => match from.text("on").as_deref() {
            Some("account") => SummaryStands::WaitsForAccount,
            Some("person") => SummaryStands::WaitsForSignIn,
            Some("capacity") => SummaryStands::WaitsForModel,
            Some("spend_limit") if code.as_deref() == Some("totals_unsynced") => {
                SummaryStands::WaitsForSpendCheck
            }
            Some("spend_limit") => SummaryStands::WaitsForSpendLimit,
            _ => SummaryStands::Waits,
        },
        // Only after a run that has failed there is a moment for the next one.
        ("paused", _) if next_try.is_some() && message.is_none() => {
            SummaryStands::PausedAfterFailure
        }
        ("paused", _) => SummaryStands::Paused,
        ("idle", Some("finished")) => SummaryStands::Finished,
        ("idle", Some("stopped")) if is_history_changed(run.as_ref()) => {
            SummaryStands::StoppedByAChange
        }
        ("idle", Some(_)) => SummaryStands::Stopped,
        // Nothing runs, or a newer computer says something that this version of the app has no words for.
        _ => return Ok(None),
    };
    Ok(Some(Summary {
        stands,
        message: message.map(|text| text.as_ref().into()),
        reasons,
        progress: (count("done_messages").zip(count("total_messages")))
            .map(|(done, all)| Progress { done, all }),
        waiting: from
            .count("unsummarized_messages")
            .filter(|_| run.is_none() && !is_idle),
        run: (stands == SummaryStands::Running)
            .then(|| count("runs_done")?.checked_add(1))
            .flatten(),
        began_at: moment("started_ms"),
        next_try: next_try.filter(|_| !is_idle),
        ended_at: moment("ended_ms"),
    }))
}

fn is_summary_message(text: &str) -> bool {
    use phone_words::signs::{belongs_to_the_last, is_control, is_invisible};
    text.chars().take(501).count() <= 500
        && text
            .chars()
            .any(|c| !c.is_whitespace() && !belongs_to_the_last(c))
        && !text.chars().any(|c| is_control(c) || is_invisible(c))
}

fn is_history_changed(run: Option<&Members<'_>>) -> bool {
    run.is_some_and(|run| run.text("reason").as_deref() == Some("history_changed"))
}

/// Whether a notice of Magic Context is about this chat. One that can't be read may be.
pub(crate) fn is_about(body: &[u8], at: &Address) -> bool {
    let sessions = || Members::of_answer(body).ok()?.list("sessions");
    let Some(sessions) = sessions() else {
        return true;
    };
    sessions.into_iter().any(|one| {
        Members::of(one).is_none_or(|one| {
            one.text("harness").as_deref() == Some(&at.harness)
                && one.text("session").as_deref() == Some(&at.session)
        })
    })
}

/// Whether a notice of Magic Context only says from where on it tells of changes. The first one of each watch does.
pub(crate) fn is_beginning(body: &[u8]) -> bool {
    let kind = |its: Members<'_>| its.text("kind").as_deref() == Some("resync");
    Members::of_answer(body).is_ok_and(kind)
}

/// Whether a refusal says that Magic Context has nothing of a chat before its next message. The same code without this reason comes
/// from a chat that is being loaded, and there the answer can be there in a moment.
pub(crate) fn starts_with_next_message(code: &str, detail: Option<&[u8]>) -> bool {
    let reason = || {
        Members::of_answer(detail?)
            .ok()?
            .text("reason")
            .map(|its| its.into_owned())
    };
    code == "store_unavailable" && reason().as_deref() == Some("waits_for_next_message")
}

/* ------------------------------------------------------------- why a history was rebuilt */

/// The reasons that an answer has, by their views. `None` if Magic Context can't say it just now.
pub(crate) fn reasons(body: &[u8]) -> Result<Option<Vec<(u64, Rebuilt)>>, Unexpected> {
    let answer = Members::of_answer(body)?;
    if answer.text("state").as_deref() != Some("ready") {
        return Ok(None);
    }
    let decisions = (answer.list("decisions")).ok_or_else(|| Unexpected::missing("decisions"))?;
    let read = decisions.into_iter().filter_map(|raw| {
        let from = Members::of(raw)?;
        Some((from.count("view_version")?, rebuilt(&from)?))
    });
    Ok(Some(read.collect()))
}

fn rebuilt(from: &Members<'_>) -> Option<Rebuilt> {
    let changes = from.object("changes");
    let has_changed = |name: &str| (changes.as_ref()).is_some_and(|changes| changes.is_true(name));
    Some(Rebuilt {
        why: match &*from.text("cause")? {
            "over_limit" => RebuiltFor::Full,
            "cache_lost" => RebuiltFor::CacheLost,
            "history_changed" => RebuiltFor::HistoryChanged,
            "history_refresh" => RebuiltFor::Refresh,
            "execute" => RebuiltFor::OwnChanges,
            "explicit_flush" => RebuiltFor::Asked,
            other => RebuiltFor::Other(other.into()),
        },
        in_an_emergency: from.is_true("emergency"),
        fate: match from.text("status").as_deref() {
            Some("refused") => Some(Fate::Refused),
            Some("undelivered") => Some(Fate::NotDelivered),
            _ => None,
        },
        model: (changes.as_ref())
            .and_then(|changes| changes.object("model"))
            .map(|model| OtherModel {
                before: model.text("prev").map(Into::into),
                after: model.text("new").map(Into::into),
            }),
        instructions_changed: has_changed("system_prompt"),
        tools_changed: has_changed("tool_set"),
        dropped: (from.count("dropped_count").filter(|count| *count > 0)).map(|messages| Dropped {
            messages,
            tokens: from.count("dropped_tokens").filter(|tokens| *tokens > 0),
        }),
    })
}
