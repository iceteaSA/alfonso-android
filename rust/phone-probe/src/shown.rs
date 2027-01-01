//! A page as JSON, with what a person would see on it, as codes. For tests and logs of an empty computer, and never for the app.
//!
//! Moments are ages or spans in milliseconds, because the clock of whoever reads them may be another one.

use std::fmt::Debug;

use phone_core::phone_changes::{HereHeard, PersonIs};
use phone_core::phone_documents::WebPage;
use phone_core::phone_join::{self, OfferRow, OfferSheet, OfferState, Page, Proof, Trouble};
use phone_core::phone_question::{Answering, FormField, Settled};
use phone_core::{
    AppFacts, HomeRow, LaneRow, Lanes, LeavingStep, Millis, NeedsKey, NeedsRow, Older, Reach,
    Speech, Standing, ToldPerson, Words, phone_approval, phone_question,
};
use serde_json::{Value, json};

use crate::chat::{Chat, is_complete};
use crate::clock::real;
use crate::lines::PageName;
use crate::pages::{Fonso, Pages};
use crate::rows;
use crate::running;

/// The name of a variant as a code: `NotAnswering { .. }` is `not_answering`. Every page type of the core begins its `Debug` text with
/// the name, also those that hide what they hold.
pub fn code(value: &impl Debug) -> String {
    let mut code = String::new();
    let text = format!("{value:?}");
    for letter in text.chars().take_while(|its| its.is_alphanumeric()) {
        if letter.is_uppercase() && !code.is_empty() {
            code.push('_');
        }
        code.extend(letter.to_lowercase());
    }
    code
}

pub fn age(moment: Option<Millis>) -> Option<Millis> {
    moment.map(|moment| real() - moment)
}

fn left(moment: Option<Millis>) -> Option<Millis> {
    moment.map(|moment| moment - real())
}

/// What a computer was told last about where the person is. `name` is what the computer is called.
pub fn told(told: &ToldPerson, name: &str, now: Millis) -> Value {
    let (state, focus) = match &told.person {
        PersonIs::InFront { chat_of } => ("active", chat_of.as_deref()),
        PersonIs::InBack => ("background", None),
        PersonIs::Locked => ("locked", None),
    };
    let refused = match &told.heard {
        Some(HereHeard::Refused(code)) => Some(code),
        _ => None,
    };
    json!({
        "computer": name,
        "state": state,
        "focus": focus,
        "heard": told.heard.as_ref().map_or_else(|| "on_its_way".to_owned(), code),
        "code": refused,
        "age_ms": now - told.at,
    })
}

/// The page as it is now. `None` when it isn't there.
pub fn page(pages: &Pages, name: &PageName) -> Option<Value> {
    match name {
        PageName::App => pages.app.as_ref().map(app),
        PageName::Home => pages.home.as_ref().map(|(rows, facts)| {
            json!({
                "page": "home",
                "fonsos": rows.iter().map(fonso_row).collect::<Vec<_>>(),
                "chosen": facts.chosen.as_ref().map(|id| id.as_str()),
                "names_read": facts.names_read,
                "paired": facts.paired,
                "offline": facts.offline,
            })
        }),
        PageName::Bell => pages.bell.as_ref().map(|(rows, facts)| {
            let silent = facts.silent.iter().map(|its| {
                json!({
                    "computer": &*its.name.name,
                    "refused": its.refused,
                    "last_answer_ms": age(its.last_answer),
                })
            });
            json!({
                "page": "bell",
                "questions": facts.questions,
                "approvals": facts.approvals,
                "notices": facts.notices,
                "nothing_waits": facts.nothing_waits,
                "offline": facts.offline,
                "silent": silent.collect::<Vec<_>>(),
                "rows": rows.iter().map(need).collect::<Vec<_>>(),
            })
        }),
        PageName::Fonso { fonso: named } => {
            let page = pages.fonso.as_ref()?;
            let is_it = page.id.as_str() == named
                || pages
                    .fonso_named(named)
                    .is_some_and(|row| row.fonso == page.id);
            is_it.then(|| fonso(page))
        }
        PageName::Question { question: id } => {
            let (_, page) = pages.question.as_ref()?;
            (page.question.as_str() == id).then(|| question(page))
        }
        PageName::Approval { approval: id, .. } => {
            let (_, page) = pages.approval.as_ref()?;
            (page.id == *id).then(|| approval(page))
        }
        PageName::Chat { fonso, words, .. } => {
            let page = pages.chat_of(fonso)?;
            let commands = pages.commands_of(fonso)?;
            let mut chat = chat(page, words.or(page.words));
            chat["commands"] = running::beside(&commands);
            Some(chat)
        }
        PageName::Step { fonso, words } => {
            let its = pages.chat.as_ref()?.fonso.as_str();
            pages.step_of(fonso)?.json(its, *words)
        }
        PageName::Search { fonso, words } => {
            let its = pages.chat.as_ref()?.fonso.as_str();
            pages.search_of(fonso)?.json(its, *words)
        }
    }
}

/// A chat with all rows that its page has, in their order.
fn chat(page: &Chat, words: Option<usize>) -> Value {
    json!({
        "page": "chat",
        "fonso": page.fonso.as_str(),
        "facts": rows::facts(&page.facts),
        "complete": is_complete(page),
        "rows": page.rows.iter().map(|row| rows::row(row, words)).collect::<Vec<_>>(),
    })
}

/// Which screen there is at all. **Without the words of a pairing and the code of a request:** this page also comes unasked, and only
/// the command that waits for them gets them.
fn app(facts: &AppFacts) -> Value {
    json!({
        "page": "app",
        "stage": code(&facts.stage),
        "computers": facts.computers.iter().map(|row| json!({
            "name": &*row.name.name,
            "stands": reach_code(row.reach),
            "fonsos": row.fonsos,
            "proof": proof_code(&row.proof),
        })).collect::<Vec<_>>(),
        "joining": facts.joining.as_ref().map(joining),
        "account_computers": facts.account_computers.as_ref().map(|its| json!({
            "can_confirm": its.can_confirm,
            "rows": its.rows.iter().map(|row| json!({
                "name": &*row.name.name,
                "online": row.is_online,
                "command": row.command,
            })).collect::<Vec<_>>(),
        })),
        "unfinished": facts.unfinished.iter().map(|its| &*its.name).collect::<Vec<_>>(),
        "offer": facts.offer.as_ref().map(offer),
        "leaving": facts.leaving.as_ref().map(|leaving| match &leaving.step {
            LeavingStep::Refused(word) => json!({"step": "refused", "word": word}),
            step => json!({"step": code(step)}),
        }),
        "account_trouble": facts.account_trouble.map(|its| code(&its)),
        "signed_out": facts.signed_out.map(|its| code(&its.why)),
        "lost": facts.lost.as_ref().map(code),
        "storage_full": facts.storage_full,
    })
}

/// The sheet of a computer that offers others.
pub fn offer(sheet: &OfferSheet) -> Value {
    let row = |row: &OfferRow| match &row.state {
        OfferState::NotPaired(why) => {
            json!({"name": row.name, "state": "not_paired", "why": code(why)})
        }
        state => json!({"name": row.name, "state": code(state)}),
    };
    json!({
        "from": sheet.from,
        "step": code(&sheet.step),
        "computers": sheet.computers.iter().map(row).collect::<Vec<_>>(),
        "left_out": sheet.left_out.iter().map(|its| json!({
            "claimed": its.claimed,
            "fingerprint": its.fingerprint,
        })).collect::<Vec<_>>(),
    })
}

fn joining(page: &Page) -> Value {
    let step = code(page);
    match page {
        Page::SignIn {
            under_way,
            trouble,
            phone_name,
            ..
        } => json!({
            "step": step,
            "phone_name": phone_name,
            "under_way": under_way.is_some(),
            "trouble": trouble.as_ref().map(trouble_code),
        }),
        Page::Joining {
            trouble: Some(trouble @ (Trouble::Proxy(_) | Trouble::AccountKeyUnproven)),
        } => {
            json!({"step": step, "no_connection": false, "trouble": trouble_code(trouble)})
        }
        Page::Joining { trouble } => json!({"step": step, "no_connection": trouble.is_some()}),
        Page::WaitingForApproval {
            since,
            stopping,
            account_key_unproven,
            ..
        } => {
            let mut view =
                json!({"step": step, "waits_ms": age(Some(*since)), "stopping": code(stopping)});
            if *account_key_unproven {
                view["trouble"] = json!("account_key_unproven");
            }
            view
        }
        Page::Pairing { name, phase, .. } => {
            json!({"step": step, "computer": name, "phase": code(phase)})
        }
        Page::Paired { name, proof } => {
            json!({"step": step, "computer": name, "proof": proof_code(proof)})
        }
        Page::PairingEnded { name, why, .. } => {
            json!({"step": step, "computer": name, "why": code(why)})
        }
        Page::Confirming { name, phase, .. } => {
            json!({"step": step, "computer": name, "phase": code(phase)})
        }
        Page::ConfirmingEnded {
            name,
            confirmer,
            why,
            again,
            is_checking,
            ..
        } => json!({
            "step": step, "computer": name, "confirmer": confirmer, "why": code(why),
            "again": code(again), "is_checking": is_checking,
        }),
        Page::NoComputer { after_all } => json!({"step": step, "after_all": after_all}),
        Page::EmailCode { .. } | Page::Done => json!({"step": step}),
    }
}

/// The reason of a refusal instead of the word "refused", when there's a better one.
pub fn trouble_code(trouble: &Trouble) -> String {
    match trouble {
        Trouble::Refused(phone_join::Refusal::Refused) => "refused".to_owned(),
        Trouble::Refused(why) => code(why),
        trouble => code(trouble),
    }
}

/// What a computer says about the phone's proof: `not_accepted` with its reason behind a colon.
pub fn proof_code(proof: &Proof) -> String {
    match proof {
        Proof::NotAccepted(reason) => format!("not_accepted:{}", code(reason)),
        proof => code(proof),
    }
}

/// How a computer stands to the phone, in the words of the condition that waits for it.
pub fn reach_code(reach: Reach) -> &'static str {
    match reach {
        Reach::Answering => "answering",
        Reach::Connecting { .. } => "connecting",
        Reach::Silent { .. } => "not_answering",
        Reach::Updating => "updating",
        Reach::Refused { .. } | Reach::NotPaired { .. } => "refused",
        Reach::TooOld {
            older: Older::ThisApp,
            ..
        } => "app_too_old",
        Reach::TooOld {
            older: Older::TheOther,
            ..
        } => "computer_too_old",
    }
}

fn fonso_row(row: &HomeRow) -> Value {
    let since = match row.standing {
        Standing::Refused { last_answer }
        | Standing::TooOld { last_answer, .. }
        | Standing::NotAnswering { last_answer }
        | Standing::Connecting { last_answer } => last_answer,
        Standing::MovedAway { at } | Standing::Failed { at } => Some(at),
        Standing::NotRunning { ended_at } => ended_at,
        Standing::Idle { since } => since,
        _ => None,
    };
    let to = match &row.standing {
        Standing::SwitchingTo { program } | Standing::SwitchStuck { program } => {
            Some(program.word())
        }
        Standing::MovingTo { computer, .. } => computer.as_ref().map(|its| &*its.name),
        Standing::Elsewhere { name, .. } => name.as_deref(),
        _ => None,
    };
    let says = match (&row.standing, &row.speech) {
        (Standing::Held { says, .. }, _) => says.as_deref(),
        (_, Speech::Words(words)) => Some(&*words.text),
        _ => None,
    };
    let lanes = match &row.lanes {
        Lanes::Listed { lanes, .. } => {
            let lane = |lane: &phone_core::Lane| {
                json!({
                    "title": &*lane.title,
                    "done": lane.done,
                    "active": lane.active,
                    "waiting_for_others": lane.waiting_for_others,
                    "waiting_for_person": lane.waiting_for_person,
                    "pending": lane.pending,
                })
            };
            lanes.iter().map(lane).collect::<Vec<_>>().into()
        }
        lanes => Value::from(code(lanes)),
    };
    json!({
        "id": row.fonso.as_str(),
        "name": row.name.as_deref(),
        "tag": row.tag.as_deref(),
        "project": row.project.as_deref(),
        "is": code(&row.standing),
        "since_ms": age(since),
        "to": to,
        "mood": code(&row.mood),
        "quiet": row.quiet.map(|its| code(&its)),
        "waiting": row.badge.waiting,
        "waiting_is_exact": row.badge.exact,
        "says": says,
        "lanes": lanes,
        "computer": row.computer.as_ref().map(|its| &*its.name),
        "computer_stands": row.reach.map(reach_code),
    })
}

fn need(row: &NeedsRow) -> Value {
    let (kind, id) = match &row.key {
        NeedsKey::Question(id) => ("question", id.as_str()),
        NeedsKey::Approval(key) => ("approval", key.id.as_str()),
        NeedsKey::Feature(key) => ("feature", &*key.code),
    };
    let words = match &row.words {
        Words::Text(words) => Some(&**words),
        _ => None,
    };
    json!({
        "kind": kind,
        "id": id,
        "fonso": row.fonso.as_ref().and_then(|its| its.name.as_deref()),
        "computer": row.computer_name.as_ref().map(|its| &*its.name),
        "computer_stands": reach_code(row.reach),
        "words": words,
        "stops": row.stops,
        "hard_to_undo": row.hard_to_undo,
        "kept": row.kept,
        "ended": row.ended,
        "asked_ms": age(row.asked_at),
        "decides_in_ms": left(row.decides_at),
        "ends_in_ms": left(row.ends_at),
        "readable": row.readable,
    })
}

fn fonso(page: &Fonso) -> Value {
    let lane = |row: &LaneRow| {
        let items = row.lane.items.iter();
        json!({
            "title": row.lane.title.as_str(),
            "says": row.lane.status.as_ref().map(|its| &its.text),
            "later": row.later.is_some(),
            "waits_for_you": row.lane.waits_for_you,
            "items": items
                .map(|item| json!({"text": item.text.text, "is": code(&item.bead)}))
                .collect::<Vec<_>>(),
        })
    };
    let board = &page.facts.board;
    json!({
        "page": "fonso",
        "id": page.id.as_str(),
        "row": page.facts.row.as_ref().map(fonso_row),
        "needs": page.needs.iter().map(need).collect::<Vec<_>>(),
        "board": code(&board.state),
        "board_as_of_ms": age(board.as_of),
        "board_trouble": board.trouble.map(|its| code(&its)),
        "lanes": page.lanes.iter().map(lane).collect::<Vec<_>>(),
    })
}

/// How a question has ended, and who has answered it.
pub fn question_end(settled: &Settled) -> Value {
    let by = match settled {
        Settled::Answered { by, .. } => by.map(|its| code(&its)),
        _ => None,
    };
    json!({"end": code(settled), "by": by})
}

fn question(page: &phone_question::Page) -> Value {
    let options = |labels: Vec<(&str, bool)>| -> Vec<Value> {
        let option = |(label, chosen)| json!({"label": label, "chosen": chosen});
        labels.into_iter().map(option).collect()
    };
    let answering = match &page.answering {
        Some(Answering::Plain { options: rows, .. }) => {
            let rows = rows.iter().map(|its| (&*its.label, its.is_chosen));
            json!({"kind": "plain", "options": options(rows.collect())})
        }
        Some(Answering::Form { questions, .. }) => {
            let rows = questions.iter().map(|row| {
                let rows = match &row.field {
                    FormField::Options { options, .. } => options.as_slice(),
                    _ => &[],
                };
                let rows = rows.iter().map(|its| (&*its.label, its.is_chosen));
                json!({"title": &*row.title, "options": options(rows.collect())})
            });
            json!({"kind": "form", "questions": rows.collect::<Vec<_>>()})
        }
        Some(Answering::Proposal { .. }) => json!({"kind": "proposal"}),
        Some(Answering::Cannot(why)) => json!({"kind": "cannot", "why": code(why)}),
        None => Value::Null,
    };
    let end = match &page.state {
        phone_question::State::Settled(settled) => question_end(settled),
        _ => Value::Null,
    };
    json!({
        "page": "question",
        "id": page.question.as_str(),
        "state": code(&page.state),
        "end": end,
        "words": page.about.as_ref().and_then(|its| its.question.as_ref()).map(|its| its.plain()),
        "answering": answering,
        "can_send": page.can.send.map_or_else(|why| code(&why), |()| "yes".to_owned()),
        "can_dismiss": page.can.dismiss.map_or_else(|why| code(&why), |()| "yes".to_owned()),
        "notice": page.notice.as_ref().map(code),
        "photos": photos(page.answer_photos.as_ref()),
        "photos_back": photos(page.back_photos.as_ref()),
        "brings_photos": page.sending.and_then(|its| its.brings_photos).map(|far| {
            json!({"number": far.number, "of": far.of, "percent": far.percent})
        }),
    })
}

/// How many photos stand beside a field, and why one of them couldn't go the last time. `None` when the field takes none.
fn photos(photos: Option<&phone_question::Photos>) -> Value {
    photos.map_or(Value::Null, |its| {
        let problem = its.photos.iter().find_map(|photo| photo.problem.as_ref());
        json!({"count": its.photos.len(), "problem": problem.map(code)})
    })
}

/// How an approval has ended, and who has ended it.
pub fn approval_end(settled: &phone_approval::Settled) -> Value {
    json!({
        "end": code(&settled.how),
        "by": code(&settled.by),
        "outcome": settled.outcome.as_ref().map(code),
    })
}

fn approval(page: &phone_approval::Page) -> Value {
    let end = match &page.state {
        phone_approval::State::Settled(settled) => approval_end(settled),
        _ => Value::Null,
    };
    let options = page.options.iter().map(|its| {
        json!({
            "id": its.id,
            "label": its.label.text,
            "allows": its.allows,
            "dangerous": its.is_dangerous,
            "two_taps": its.takes_two_taps,
            "needs_check": its.needs_check,
            "ready": its.is_ready,
        })
    });
    json!({
        "page": "approval",
        "id": page.id,
        "state": code(&page.state),
        "end": end,
        "title": page.what.as_ref().and_then(|its| its.title.as_ref()).map(|its| &its.text),
        "options": options.collect::<Vec<_>>(),
        "text": page.text.as_ref().map(|text| match text.is {
            phone_approval::TextIs::Here { was_read: true, .. } => "read",
            phone_approval::TextIs::Here { .. } => "here",
            phone_approval::TextIs::Opening => "opening",
            phone_approval::TextIs::Failed => "failed",
            phone_approval::TextIs::NotOnThisPhone => "not_on_this_phone",
        }),
        "only_decline": page.only_decline.map(|its| code(&its)),
        "line": page.line.as_ref().map(code),
    })
}

/// A page of the web that a Fonso made: what it can have, and what was left out.
pub fn web_page(web: &WebPage) -> Value {
    let files = web
        .files
        .all()
        .iter()
        .map(|file| json!({ "path": &*file.path, "mime": &*file.mime, "size": file.size }));
    let left_out = web
        .left_out
        .iter()
        .map(|its| json!({ "path": &*its.path, "reason": code(&its.reason) }));
    json!({
        "address": &*web.address,
        "network": web.network,
        "runs_fully": web.runs_fully,
        "files": files.collect::<Vec<_>>(),
        "left_out": left_out.collect::<Vec<_>>(),
    })
}
