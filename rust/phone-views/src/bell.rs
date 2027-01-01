//! The rows of the bell: everything that waits for the person.

use std::{collections::HashMap, sync::Arc};

use phone_merge::{
    ApprovalKey, ApprovalRow, ComputerKey, FonsoId, FonsoRow, Keyed, Merged, Millis, QuestionId,
    QuestionRow,
};
use review_news::News;

use crate::{
    computers::{ComputerName, Computers, OneComputer},
    faces::{Face, FaceIn, Faces},
    facts::{self, Facts, Words},
    input::{BellOrder, Older, Reach},
    page::Row,
    review_news::ReviewSeen,
};

/// What a row of the bell is about.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NeedsKey {
    /// An approval, by its computer and its id there.
    Approval(ApprovalKey),
    /// A question. It keeps its id when it moves to another computer with its Fonso.
    Question(QuestionId),
    /// Something that waits at one of the other pages of the app.
    Feature(WaitsKey),
}

/// Something that waits for the person at a page that these lists don't know. The screens have the sentence for it, by the code.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WaitsKey {
    /// The name of the feature whose page it is.
    pub feature: Arc<str>,
    /// What it is, in a word of that feature.
    pub code: Arc<str>,
    /// The computer that it's about.
    pub computer: ComputerKey,
    /// Since when it waits.
    pub since: Millis,
}

/// One thing that waits for the person.
#[derive(Clone, Debug, PartialEq)]
pub struct NeedsRow {
    /// What it is.
    pub key: NeedsKey,
    /// The computer that gets the answer.
    pub computer: ComputerKey,
    /// The revision of the question, or the round of the approval. An answer names it, and the computer refuses one to
    /// an older version. `None` if the row can't be read.
    pub answer_to: Option<i64>,
    /// The Fonso it counts for. `None` when it belongs to nobody that the computers list.
    pub fonso: Option<Asker>,
    /// A worker of the Fonso asks, and not the Fonso itself.
    pub by_worker: bool,
    /// What it's about. Always [`Words::Missing`] for a [`NeedsKey::Feature`], which has a code instead.
    pub words: Words,
    /// The app's heading and headline for an approval, separate from the row's facts.
    pub approval_words: Option<approval_words::GlanceWords>,
    /// What the asking Fonso changed or replied to, if it hasn't been seen on this phone.
    pub review_news: Option<sentences::Sentence>,
    /// Whoever asks stands still until it's answered.
    pub stops: bool,
    /// The answer can hardly be taken back, or a wrong one does damage. Always `false` for a signed approval, because
    /// the warning stands outside of the signed text.
    pub hard_to_undo: bool,
    /// What the draft is called that comes with an approval. The draft itself is never in a row.
    pub draft: Option<Arc<str>>,
    /// The person has kept it for later. It stands at the end and isn't counted.
    pub kept: bool,
    /// When it was asked.
    pub asked_at: Option<Millis>,
    /// When the Fonso goes on by its own default if the person doesn't answer. `None` if it waits for the answer.
    pub decides_at: Option<Millis>,
    /// When the approval ends by itself.
    pub ends_at: Option<Millis>,
    /// That moment is over by this phone's clock. It isn't counted any more, and stays here until its computer says that
    /// it's gone: the phone's clock may be wrong, and the computer decides.
    pub ended: bool,
    /// The name of [`computer`](Self::computer). A question has it only when several computers are paired, an approval
    /// always: whoever allows something has to see where.
    pub computer_name: Option<Arc<ComputerName>>,
    /// Whether that computer answers.
    pub reach: Reach,
    /// `false` when this version of the app can't read it. It still waits, but it can't be opened.
    pub readable: bool,
    /// The Fonso is moving to another computer, and for the moment none lists the question. An answer has to wait.
    pub moving: bool,
}

impl Keyed for NeedsRow {
    type Key = NeedsKey;
    fn key(&self) -> &NeedsKey {
        &self.key
    }
}

impl Row for NeedsRow {
    fn for_a_tap(&self) -> Self {
        let mut row = self.clone();
        row.review_news = None;
        if let Some(asker) = &mut row.fonso {
            asker.face = Face::default();
        }
        row
    }
}

/// The Fonso that something waits at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asker {
    /// The Fonso.
    pub fonso: FonsoId,
    /// Its name, as on the home page.
    pub name: Option<Arc<str>>,
    /// Its picture, in the size of a list, and its color.
    pub face: Face,
}

/// What the account's service has, as far as the bell shows it beside its own rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OfTheAccount {
    /// How many requests wait.
    pub waiting: u32,
    /// None waits, and the service has just said so. While nobody could ask it, this is `false`.
    pub nothing_waits: bool,
}

/// What stands beside the rows of the bell.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BellFacts {
    /// How many approvals wait. What has ended isn't among them.
    pub approvals: u32,
    /// How many questions wait. What is kept for later isn't among them.
    pub questions: u32,
    /// How many requests of the account wait: new devices and removals. They have a page of their own, and here is only what they
    /// add to the badge, which is the sum of the five numbers: `approvals`, `questions`, this one, `features` and `notices`.
    pub account: u32,
    /// How many things wait at other pages: the rows with a [`NeedsKey::Feature`].
    pub features: u32,
    /// How many notices are unread, by the last word of each computer. They have a page of their own, too. A computer that is away
    /// counts with what it said before, and a single notice that was read on this phone counts until its computer has heard of it.
    /// Those that were read all together don't count from then on, see [`Input::NoticesRead`](crate::Input::NoticesRead).
    pub notices: u32,
    /// The order that the person has chosen.
    pub order: BellOrder,
    /// The computers that don't answer or don't accept this phone any more, in the order of pairing. One that is being
    /// updated isn't among them, because it comes back by itself. Neither is one for which the person has switched the alerts off.
    pub silent: Vec<SilentComputer>,
    /// The computers whose questions or approvals couldn't be read when they last sent them, in the order of pairing. Something may
    /// wait there that isn't in the rows, and rows that are there may be over. Without those whose alerts are off, as in
    /// [`silent`](Self::silent).
    pub unreadable: Vec<UnreadableComputer>,
    /// The phone itself has no network. Then it isn't the computers' fault that they don't answer.
    pub offline: bool,
    /// Whether the page may say that nothing waits. It may only when nothing does, every computer answers, the questions and
    /// approvals of each have been read, and the account has just said that it has no request either. It's never `true` beside
    /// something [`unreadable`](Self::unreadable).
    ///
    /// A computer whose alerts are off keeps nobody from it while it's away or can't be read. Otherwise the page would wait for a word
    /// without saying whose.
    ///
    /// **Unread [`notices`](Self::notices) count, too,** although none of them needs an answer: they are in the badge, and a page that
    /// said "nothing" beside a badge of three would be wrong.
    pub nothing_waits: bool,
}

/// A computer that doesn't answer, can't talk to this app, or doesn't accept this phone any more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SilentComputer {
    /// The computer.
    pub computer: ComputerKey,
    /// Its name.
    pub name: Arc<ComputerName>,
    /// When it has answered last. `None` if it never has.
    pub last_answer: Option<Millis>,
    /// `true` if it doesn't accept this phone any more, `false` if it only doesn't answer.
    pub refused: bool,
    /// It and this app can't talk to each other until this one of the two is updated.
    pub too_old: Option<Older>,
}

/// A computer that has sent a list which this version of the app can't read as a whole. It's gone from here as soon as the list can be
/// read again. A single row that can't be read isn't meant, see [`NeedsRow::readable`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnreadableComputer {
    /// The computer.
    pub computer: ComputerKey,
    /// Its name.
    pub name: Arc<ComputerName>,
    /// Which of its lists. Never empty.
    pub parts: Vec<BellPart>,
}

/// One of the two lists that a computer has for the bell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BellPart {
    /// The questions.
    Questions,
    /// The approvals.
    Approvals,
}

/// What waits at other pages, the approvals, and then the questions.
pub(crate) fn rows(
    at_features: &[WaitsKey],
    merged: &Merged<Facts>,
    fonso: impl Fn(&FonsoId) -> Option<usize>,
    computers: &Computers<'_>,
    faces: &Faces,
    (order, language, seen): (BellOrder, phone_causes::Language, Option<&ReviewSeen>),
    real: Millis,
) -> Vec<NeedsRow> {
    let asker = |id: Option<&FonsoId>| {
        let row: &FonsoRow<Facts> = merged.fonsos.get(fonso(id?)?)?;
        Some(Asker {
            fonso: row.fonso.clone(),
            name: row.name.who.name.clone(),
            face: faces.of(&row.fonso, FaceIn::Bell),
        })
    };
    let mut rows: Vec<NeedsRow> = (at_features.iter())
        .map(|its| at_a_feature(its, computers))
        .collect();
    rows.sort_by_cached_key(|row| place_in_order(row, order));
    let mut approvals: Vec<NeedsRow> = (merged.approvals.iter())
        .map(|row| {
            let shown = row.fonso.as_ref().filter(|_| row.carry.shows_fonso);
            approval(row, asker(shown), computers, real, language)
        })
        .collect();
    approvals.sort_by_cached_key(|row| place_in_order(row, order));
    rows.append(&mut approvals);
    let mut questions: Vec<NeedsRow> = (merged.questions.iter())
        .map(|row| question(row, asker(row.fonso.as_ref()), computers, seen, language))
        .collect();
    questions.sort_by_cached_key(|row| place_in_order(row, order));
    by_fonso(&mut questions);
    rows.append(&mut questions);
    rows
}

/// What is put aside comes last. Before it, whatever stops a Fonso comes first, and then the time decides. What has no
/// moment comes after everything that has one, in both directions. The key at the end makes the order the same each time.
fn place_in_order(row: &NeedsRow, order: BellOrder) -> impl Ord + use<> {
    let moment = row.asked_at.map(|at| match order {
        BellOrder::OldestFirst => at,
        // Turns the order around, and unlike a minus it can't overflow.
        BellOrder::NewestFirst => !at,
    });
    (
        row.kept || row.ended,
        !row.stops,
        moment.is_none(),
        moment,
        row.key.clone(),
    )
}

/// Puts the questions of each Fonso together. The groups stand in the order of their first question, and in a group
/// the questions keep their order. Those that belong to nobody are a group, too.
fn by_fonso(questions: &mut [NeedsRow]) {
    let mut groups: HashMap<Option<FonsoId>, usize> = HashMap::new();
    let group_of = |row: &NeedsRow| row.fonso.as_ref().map(|asker| asker.fonso.clone());
    for row in questions.iter() {
        let next = groups.len();
        groups.entry(group_of(row)).or_insert(next);
    }
    questions.sort_by_cached_key(|row| groups.get(&group_of(row)).copied());
}

fn question(
    from: &QuestionRow<Facts>,
    fonso: Option<Asker>,
    computers: &Computers<'_>,
    seen: Option<&ReviewSeen>,
    language: sentences::Language,
) -> NeedsRow {
    let facts = &from.carry;
    let computer = computers.find(&from.computer);
    let review_news = seen
        .zip(facts.review_facts.as_deref())
        .and_then(|(seen, facts)| {
            let name = fonso
                .as_ref()
                .and_then(|asker| asker.name.as_deref())
                .unwrap_or_default();
            seen.with_question(
                from.fonso.as_ref(),
                &from.question,
                facts,
                |files, reviews, until| {
                    News::of_question(files, reviews, until).on_card(name, language)
                },
            )
        });
    NeedsRow {
        key: NeedsKey::Question(from.question.clone()),
        computer: from.computer.clone(),
        answer_to: from.readable.then_some(from.revision),
        fonso,
        by_worker: facts.by_worker,
        words: facts.words.clone(),
        approval_words: None,
        review_news,
        stops: from.stops,
        hard_to_undo: facts.hard_to_undo,
        draft: None,
        kept: facts.kept,
        asked_at: from.asked_at,
        decides_at: facts.decides_at,
        ends_at: None,
        ended: false,
        computer_name: computer
            .filter(|_| computers.are_several())
            .map(|its| its.name.clone()),
        reach: computer.map_or(Reach::silent(None), |its| its.reach),
        readable: from.readable,
        moving: !from.listed,
    }
}

fn approval(
    from: &ApprovalRow<Facts>,
    fonso: Option<Asker>,
    computers: &Computers<'_>,
    real: Millis,
    language: phone_causes::Language,
) -> NeedsRow {
    let facts = &from.carry;
    let computer = computers.find(&from.key.computer);
    let display = computer.map_or_else(String::new, |its| {
        let name = &its.name;
        match &name.mark {
            Some(mark) => format!("{} ({mark})", name.name),
            None => name.name.to_string(),
        }
    });
    let named_fonso = fonso.as_ref().and_then(|asker| {
        Some((
            asker.fonso.as_str().to_owned(),
            asker.name.as_ref()?.to_string(),
        ))
    });
    let shown = facts
        .display
        .words(&facts.glance, display, named_fonso, language);
    NeedsRow {
        key: NeedsKey::Approval(from.key.clone()),
        computer: from.key.computer.clone(),
        answer_to: from.round,
        fonso,
        by_worker: facts.by_worker,
        words: facts.words.clone(),
        approval_words: Some(shown),
        review_news: None,
        stops: from.stops,
        hard_to_undo: facts.hard_to_undo,
        draft: facts.draft.clone(),
        kept: false,
        asked_at: facts.asked_at,
        decides_at: None,
        ends_at: facts.ends_at,
        ended: facts::has_ended(facts, real),
        computer_name: computer.map(|its| its.name.clone()),
        reach: computer.map_or(Reach::silent(None), |its| its.reach),
        readable: from.readable,
        moving: false,
    }
}

/// Its computer can be unpaired by now. Then the row has no name of one.
fn at_a_feature(key: &WaitsKey, computers: &Computers<'_>) -> NeedsRow {
    let computer = computers.find(&key.computer);
    NeedsRow {
        key: NeedsKey::Feature(key.clone()),
        computer: key.computer.clone(),
        answer_to: None,
        fonso: None,
        by_worker: false,
        words: Words::Missing,
        approval_words: None,
        review_news: None,
        stops: false,
        hard_to_undo: false,
        draft: None,
        kept: false,
        asked_at: Some(key.since),
        decides_at: None,
        ends_at: None,
        ended: false,
        computer_name: computer.map(|its| its.name.clone()),
        reach: computer.map_or(Reach::silent(None), |its| its.reach),
        readable: true,
        moving: false,
    }
}

pub(crate) fn beside(
    at_features: &[WaitsKey],
    merged: &Merged<Facts>,
    computers: &Computers<'_>,
    account: OfTheAccount,
    order: BellOrder,
    offline: bool,
) -> BellFacts {
    let count = |counts: &mut dyn Iterator<Item = bool>| {
        u32::try_from(counts.filter(|counts| *counts).count()).unwrap_or(u32::MAX)
    };
    let listed = || computers.0.iter().filter(|computer| !computer.is_quiet);
    let silent = listed().filter_map(|computer| {
        let (last_answer, refused, too_old) = match computer.reach {
            Reach::Silent { last_answer, .. } => (last_answer, false, None),
            Reach::Refused { last_answer } | Reach::NotPaired { last_answer } => {
                (last_answer, true, None)
            }
            Reach::TooOld { older, last_answer } => (last_answer, false, Some(older)),
            Reach::Answering | Reach::Connecting { .. } | Reach::Updating => return None,
        };
        Some(SilentComputer {
            computer: computer.key.clone(),
            name: computer.name.clone(),
            last_answer,
            refused,
            too_old,
        })
    });
    let unreadable: Vec<_> = listed()
        .filter(|computer| !computer.unreadable.is_empty())
        .map(|computer| UnreadableComputer {
            computer: computer.key.clone(),
            name: computer.name.clone(),
            parts: computer.unreadable.clone(),
        })
        .collect();
    let notices: u64 = (computers.0.iter()).fold(0, |all, computer| {
        all.saturating_add(computer.unread_notices)
    });
    // For the merge a computer that is being updated answers, but something new may wait there that it can't say yet.
    let has_said_all = |computer: &OneComputer<'_>| {
        computer.reach == Reach::Answering
            && computer.needs_are_read
            && computer.unreadable.is_empty()
    };
    let all_have_said_it = !computers.0.is_empty()
        && (computers.0.iter()).all(|computer| computer.is_let_be() || has_said_all(computer));
    BellFacts {
        approvals: count(&mut merged.approvals.iter().map(|row| row.counts)),
        questions: count(&mut merged.questions.iter().map(|row| row.counts)),
        account: account.waiting,
        features: u32::try_from(at_features.len()).unwrap_or(u32::MAX),
        notices: u32::try_from(notices).unwrap_or(u32::MAX),
        order,
        silent: silent.collect(),
        nothing_waits: at_features.is_empty()
            && notices == 0
            && merged.questions.is_empty()
            && merged.approvals.is_empty()
            && all_have_said_it
            && account.nothing_waits,
        unreadable,
        offline,
    }
}
