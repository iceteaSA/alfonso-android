//! What Android draws for one computer's restore: finished sentences, and beside them only the facts that a tap or a bar needs.
use phone_feature::causes::{Leads, Reasons, View};
use phone_restore::{Causes, State};
use restore_words::{CauseWords, ComputerWords, NoticeWords, ProgressWords};
use sentences::Sentence;
use serde_json::{Value, json};

/// The current run, or the last one that still needs attention.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// The sheet with the parts follows only this run. Without an id nobody can tell it from another one.
    pub id: Option<String>,
    /// What stands above the card and above the sheet.
    pub heading: Sentence,
    /// What it's doing now, where there are words for it.
    pub phase: Option<Sentence>,
    /// How much of the backup has come, over all parts.
    pub progress: Option<Progress>,
    /// Why it stands as it does.
    pub causes: Vec<Cause>,
    /// Said only when nothing at all was changed.
    pub unchanged: Option<Sentence>,
    /// Said only when the lost computer has really left the account.
    pub lost_removed: Option<Sentence>,
    /// What happens next, or where the person can go on with it. The phone itself can't.
    pub continuation: Option<Sentence>,
    /// It ended before everything was back, and nobody goes on with it by itself.
    pub is_unfinished: bool,
    /// What can't be done in the chats meanwhile.
    pub chats: Option<Sentence>,
    /// The parts, in the order in which they come back.
    pub parts: Vec<Part>,
}

/// How much has come, in words and for a bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Progress {
    /// Both sizes.
    pub text: Sentence,
    /// The bytes that are there.
    pub done: i64,
    /// All of them.
    pub total: i64,
}

/// One part of the backup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// Its name for people, never the id of a service.
    pub name: Sentence,
    /// How it stands, when this app knows the word for it.
    pub state: Option<Sentence>,
    /// It's back.
    pub is_back: bool,
    /// How much of it has come.
    pub progress: Option<Progress>,
    /// Why it stands as it does.
    pub causes: Vec<Cause>,
}

/// What the computer leaves to the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checklist {
    /// Goes back with each tap. It can be another run than the one shown above the list.
    pub run: Option<String>,
    /// What stands above the list.
    pub heading: Sentence,
    /// The tasks in the computer's order. Finished ones can stay until the page is closed.
    pub rows: Vec<Task>,
}

/// One thing to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    /// The computer's id for it. An id alone doesn't mean that the box can be pressed.
    pub id: Option<String>,
    /// Whether the box can be pressed now.
    pub can_tick: bool,
    /// Whether the box looks ticked. It may show a tick that is still on its way.
    pub done: Option<bool>,
    /// The tick waits for its answer, or for a fresh reading after it.
    pub pending: bool,
    /// What there is to do. A task that is newer than this app has the general sentence for its kind.
    pub causes: Vec<Cause>,
}

/// What has become of the last tick, when it didn't go through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    /// What has happened to it.
    pub text: Sentence,
    /// Why, when the computer has said so.
    pub causes: Vec<Cause>,
}

/// A reason in the app's own words, without anything that the computer has written for a technician.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cause {
    /// What it is.
    pub text: Sentence,
    /// What helps.
    pub advice: Option<Sentence>,
    /// Where the phone can open what helps. It never stands for the tick.
    pub step: Option<Leads>,
}

pub(super) struct Shown {
    pub run: Option<Run>,
    pub checklist: Option<Checklist>,
    pub notice: Option<Notice>,
}

/// Joins the shared words with the facts they were made from, which come in the same order.
pub(super) fn shown(
    words: ComputerWords,
    card: Option<&phone_restore::Card>,
    refused: Option<&Causes>,
    view: &View<'_>,
) -> Shown {
    let facts = card.and_then(|card| card.run.as_ref());
    Shown {
        run: words
            .run
            .zip(facts)
            .map(|(words, facts)| run(words, facts, view)),
        checklist: words.checklist.zip(card).map(|(words, card)| Checklist {
            run: words.run,
            heading: words.heading,
            rows: (words.rows.into_iter().zip(&card.todo))
                .map(|(words, task)| Task {
                    id: task.id.clone(),
                    can_tick: words.key.is_some(),
                    done: words.done,
                    pending: words.pending,
                    causes: causes(words.causes, task.cause.as_ref(), view),
                })
                .collect(),
        }),
        notice: words
            .notice
            .map(|NoticeWords { text, causes: why }| Notice {
                text,
                causes: causes(why, refused, view),
            }),
    }
}

fn run(words: restore_words::RunWords, facts: &phone_restore::Run, view: &View<'_>) -> Run {
    let (chats, rows) = words
        .parts
        .map_or((None, Vec::new()), |parts| (parts.chats, parts.rows));
    Run {
        id: words.id,
        heading: words.heading,
        phase: words.phase,
        progress: words.progress.map(progress),
        causes: causes(words.causes, facts.causes.as_ref(), view),
        unchanged: words.unchanged,
        lost_removed: words.lost_removed,
        continuation: words.continuation,
        is_unfinished: matches!(
            facts.state,
            Some(State::Stopped | State::Partial | State::Expired)
        ),
        chats,
        parts: (rows.into_iter().zip(&facts.parts))
            .map(|(words, part)| Part {
                name: words.title,
                state: words.state,
                is_back: part.state == Some(phone_restore::PartState::Back),
                progress: words.progress.map(progress),
                causes: causes(
                    words.causes,
                    part.causes.as_ref(),
                    // A cause that names no part is about the one in whose row it stands.
                    &View {
                        module: part.id.as_deref().unwrap_or(view.module),
                        ..*view
                    },
                ),
            })
            .collect(),
    }
}

fn progress(words: ProgressWords) -> Progress {
    Progress {
        text: words.text,
        done: words.bytes.done,
        total: words.bytes.total,
    }
}

/// The shared words say what a cause leads to, but not to which provider or program. Those stand in the cause itself.
fn causes(words: Vec<CauseWords>, facts: Option<&Causes>, view: &View<'_>) -> Vec<Cause> {
    let facts: Vec<Value> = facts
        .and_then(|facts| serde_json::from_str(facts.json()).ok())
        .unwrap_or_default();
    // The words leave out an entry that nobody can read, so it's left out here, too.
    let mut leads: Vec<_> = facts
        .into_iter()
        .filter_map(|cause| Reasons::in_list(&json!([cause])))
        .map(|cause| cause.show(view, None).and_then(|trouble| trouble.step))
        .collect();
    if leads.len() != words.len() {
        // A cause without a link is better than one with the link of another.
        leads = vec![None; words.len()];
    }
    (words.into_iter().zip(leads))
        .map(|(words, step)| Cause {
            text: words.text,
            advice: words.advice,
            step,
        })
        .collect()
}
