//! What becomes of the questions and approvals, and everything else that the computers are told to do.
//!
//! **Each computer writes down what it has really recorded.** In the end this is what the pages are judged against: nothing
//! may be in here twice, nothing that the phone has called done may be missing, and nothing that it has called not sent may
//! ever be in here.

use std::collections::{BTreeMap, BTreeSet};

use chat_files_fakes::{Photos, digest};
use phone_core::chat_outbox::Outcome;
use phone_core::phone_changes::Answer;
use phone_core::{Call, Millis};
use serde_json::{Value, json};

use crate::computer::{bytes, names_the_features, names_what_it_reads_of_questions, params};
use crate::guards::Filed;
use crate::support::START;
use crate::talks::Own;
use crate::truth::{At, Card, Truth, moment_of};

/// The room that refuses every post.
pub const STRICT_ROOM: &str = "rm_3";

/// How a question has ended.
#[derive(Clone, Debug, PartialEq)]
pub enum How {
    Answered(String),
    Dismissed,
    Withdrawn,
}

/// A question that has ended.
#[derive(Clone, Debug)]
pub struct Ended {
    /// The computer that has recorded it.
    pub at: At,
    pub fonso: String,
    pub revision: u64,
    pub how: How,
}

/// How an approval has ended.
#[derive(Clone, Debug)]
pub struct Decided {
    card: Card,
    /// The option, and whether this phone has chosen it. `None` if it was taken back.
    pub choice: Option<(String, bool)>,
}

/// An answer or a question back of this phone, as a computer has recorded it.
#[derive(Clone, Debug)]
pub struct Said {
    pub question: String,
    pub is_answer: bool,
    pub words: String,
    /// The moment of the tap.
    pub tapped_at: Millis,
    /// The digests of its photos, in their order.
    pub photos: Vec<String>,
}

/// Everything that the computers have recorded.
#[derive(Clone, Debug, Default)]
pub struct Asked {
    /// The fingerprint of the phone, as its store says it.
    pub own_device: String,
    pub ended: BTreeMap<String, Ended>,
    pub decided: BTreeMap<(At, String), Decided>,
    /// Every answer that was really recorded: the question, its revision, the words and the computer.
    pub answers: Vec<(String, u64, String, At)>,
    /// Every request to record an answer, also a refused one, by the question and the moment of the tap.
    pub tried: BTreeMap<(String, Millis), BTreeSet<String>>,
    /// What was asked back about each question, with its moment.
    pub threads: BTreeMap<String, Vec<(String, Millis)>>,
    /// The questions that are put off, each with the moment. Those that are answered may still be here.
    pub kept: BTreeMap<String, Millis>,
    /// Do not disturb: a computer, a Fonso or nothing for all, and its end.
    pub quiet: BTreeMap<(At, String), Option<Millis>>,
    /// The claims keeping a Fonso asleep are separate from ordinary Do Not Disturb.
    pub asleep: BTreeMap<(At, String), Vec<&'static str>>,
    pub refuse_wake: bool,
    /// What each `sendId` was answered.
    receipts: BTreeMap<(At, String), Value>,
    /// The posts that a room has: computer, room, id and words.
    pub posts: Vec<(At, String, String, String)>,
    /// For each of them, by its id: which post it answers, and whether it was urgent.
    pub chosen: BTreeMap<String, (Option<u64>, bool)>,
    /// The questions that want a verdict on a document, each with its review.
    pub reviews: BTreeMap<String, String>,
    /// What the service names about other reviews on each question.
    pub review_facts: BTreeMap<String, Value>,
    /// The questions that went to another Fonso, by their ids: the computer, and the record as it's read. No list has them.
    pub for_others: BTreeMap<String, (At, Value)>,
    /// What hangs on a question.
    pub attachments: BTreeMap<String, Value>,
    /// The questions that propose to hire or to retire a Fonso, each with the members that such a record has beside those of a question.
    pub proposals: BTreeMap<String, Value>,
    /// The answers to `enumerate`, `display.model_names` and `connectors.list`. A computer refuses the one that isn't here.
    pub names: BTreeMap<&'static str, Value>,
    /// How often a list of saved keys and accounts was read.
    pub vault_lists_read: u32,
    /// What these Fonsos are in charge of.
    pub purposes: BTreeMap<String, String>,
    /// Refused posts that the person has settled.
    pub settled_posts: BTreeSet<String>,
    /// Every change that has run, in its order: computer, operation and parameters. Not one that was refused.
    pub done: Vec<(At, &'static str, Value)>,
    /// The questions say that an answer can have photos, and the computers tell in which form they take them.
    pub takes_photos: bool,
    /// What the computers have of photos that no answer has named yet.
    pub photos: Photos,
    /// Every answer and every question back of this phone, with its photos.
    pub said: Vec<Said>,
    /// What each answer or question back with photos was answered: the computer, the question, the words and the ids. The same
    /// request once more gets the same reply.
    replies: BTreeMap<(At, String, String, Vec<String>), Answer>,
    /// The clock of the world.
    pub now: Millis,
}

impl Asked {
    /// The row of an open question, as a list and a reading have it.
    pub fn record(&self, id: &str, revision: u64, fonso: &str) -> Value {
        let mut record = json!({
            "requestID": id, "question": format!("{id}, version {revision}?"),
            "revision": revision, "askerAgentID": fonso, "blocking": false,
            "askedAt": START - 100_000 + moment_of(id), "answerKind": "single", "purpose": "general",
            "options": [{ "label": "Staging" }, { "label": "Production" }],
        });
        if id.starts_with("askw") {
            record["askerAgentID"] = "agent_worker".into();
            record["headAgentId"] = fonso.into();
        }
        if let Some(thread) = self.threads.get(id) {
            let line =
                |(text, at): &(String, Millis)| json!({"who": "user", "text": text, "atMs": at});
            record["thread"] = thread.iter().map(line).collect();
        }
        if self.takes_photos {
            record["answerPhotos"] = true.into();
        }
        if let Some(review) = self.reviews.get(id) {
            record["review"] = review.as_str().into();
        }
        if let Some(reviews) = self.review_facts.get(id) {
            record["reviews"] = reviews.clone();
        }
        if let Some(Value::Object(members)) = self.proposals.get(id) {
            let record = record.as_object_mut().expect("an object");
            record.extend(members.clone());
        }
        if let Some(attachments) = self.attachments.get(id) {
            record["attachments"] = attachments.clone();
        }
        if let Some(at) = self.kept.get(id) {
            record["kept_for_later"] = json!({ "at_ms": at });
        }
        record
    }

    fn ended_record(&self, id: &str, ended: &Ended) -> Value {
        let mut record = self.record(id, ended.revision, &ended.fonso);
        match &ended.how {
            How::Answered(words) => {
                record["answer"] = words.as_str().into();
                record["answeredAt"] = START.into();
                let ours = (self.said.iter())
                    .find(|said| said.is_answer && said.question == id && said.words == *words);
                let photos = ours.map_or(0, |said| said.photos.len());
                if photos > 0 {
                    let photo = json!({"kind": "file", "mime": "image/jpeg", "sealed": true});
                    record["answerAttachments"] = vec![photo; photos].into();
                }
            }
            How::Dismissed | How::Withdrawn => {
                let word = if ended.how == How::Dismissed {
                    "dismissed"
                } else {
                    "work_ended"
                };
                record["canceledAt"] = START.into();
                record["resolution"] = word.into();
            }
        }
        record
    }

    /// Somebody else ends a question, or it's deleted without a trace.
    pub fn ends_elsewhere(
        &mut self,
        id: String,
        revision: u64,
        fonso: &str,
        at: At,
        how: usize,
        number: u64,
    ) {
        let how = match how {
            0 => How::Answered(format!("Somebody else says {number}")),
            1 => How::Withdrawn,
            _ => return,
        };
        let fonso = fonso.to_owned();
        let ended = Ended {
            at,
            fonso,
            revision,
            how,
        };
        self.ended.insert(id, ended);
    }

    pub fn card_ends_elsewhere(&mut self, key: (At, String), card: Card, how: usize) {
        let (yes, no) = match &card.signed {
            Some(filed) => (filed.yes(), "decline"),
            None => ("allow", "deny"),
        };
        let choice = match how {
            0 => Some((no.to_owned(), false)),
            1 => Some((yes.to_owned(), false)),
            _ => None,
        };
        self.decided.insert(key, Decided { card, choice });
    }

    /// A card that has ended, as its computer gives it out.
    pub fn card(&self, at: At, id: &str) -> Option<Value> {
        let decided = self.decided.get(&(at, id.to_owned()))?;
        let mut card = decided.card.json(id);
        match &decided.choice {
            Some((choice, is_ours)) => {
                card["state"] = "answered".into();
                card["answeredChoiceId"] = choice.as_str().into();
                card["answeredAtMs"] = START.into();
                let device = if *is_ours { &self.own_device } else { "2222" };
                card["answeredDevice"] = device.into();
            }
            None => card["state"] = "withdrawn".into(),
        }
        Some(card)
    }

    /// What is set for a Fonso, as its row has it.
    pub fn quiet(&self, at: At, fonso: &str) -> Option<Value> {
        let mut layers = Vec::new();
        for (whom, layer) in [("", "user_fleet"), (fonso, "user_agent")] {
            match self.quiet.get(&(at, whom.to_owned())) {
                Some(Some(until)) => layers.push(json!({"layer": layer, "until_ms": until})),
                Some(None) => layers.push(json!({ "layer": layer })),
                None => {}
            }
        }
        if let Some(claims) = self.asleep.get(&(at, fonso.to_owned())) {
            if !claims.is_empty() {
                layers.push(json!({"layer": "move_hold", "held_by": claims.iter().map(|claim| json!({"claim": claim})).collect::<Vec<_>>()}));
            }
            // Omitting the field would leave the last reported hold in place. Send an empty list to clear it.
            return Some(layers.into());
        }
        (!layers.is_empty()).then(|| layers.into())
    }

    /// How often something with this parameter has run.
    pub fn is_new(&self, at: At, send: &str) -> bool {
        !self.receipts.contains_key(&(at, send.to_owned()))
    }

    /// The first receipt under an id is the one for ever.
    pub fn receipt(&mut self, at: At, send: String, receipt: Value) -> Answer {
        answered(self.receipts.entry((at, send)).or_insert(receipt).clone())
    }

    /// The posts that this room has refused, and that nobody has settled yet.
    pub fn refused_posts(&self, at: At, room: &str) -> Vec<String> {
        let refused = self.receipts.iter().filter(|((its, send), receipt)| {
            let is_open = receipt["state"] == "rejected" && !self.settled_posts.contains(send);
            *its == at && receipt["roomId"] == room && is_open
        });
        refused.map(|((_, send), _)| send.clone()).collect()
    }

    pub fn count(&self, operation: &str, name: &str, value: &str) -> usize {
        let is_it = |(_, its, params): &&(At, &'static str, Value)| {
            *its == operation && params[name].as_str() == Some(value)
        };
        self.done.iter().filter(is_it).count()
    }
}

pub fn answered(body: Value) -> Answer {
    Answer::Body(bytes(&json!({ "result": body })))
}

pub fn refused(code: &str) -> Answer {
    Answer::Refused {
        code: code.to_owned(),
        detail: None,
        message: None,
    }
}

pub fn text(params: &serde_json::Map<String, Value>, name: &str) -> String {
    let text = params.get(name).and_then(Value::as_str);
    text.unwrap_or_else(|| panic!("no {name}")).to_owned()
}

/// What the yes to this card has to carry, if the card has a text.
pub fn challenge_of(id: &str) -> String {
    format!("challenge-of-{id}")
}

impl Truth {
    /// Where an open question is, and its revision.
    pub fn open_question(&self, id: &str) -> Option<(&String, At, u64)> {
        let mut open = self.open_questions();
        let (_, fonso, at, revision) = open.find(|(its, ..)| *its == id)?;
        Some((fonso, at, revision))
    }

    /// Why this computer doesn't change anything of this question, although it could be somewhere.
    fn refuses_for_a_move(&self, at: At, id: &str) -> Option<Answer> {
        if let Some((fonso, its, _)) = self.open_question(id) {
            let is_frozen = self.fonsos[fonso].goes_to.is_some() && !id.starts_with("askw");
            if its == at {
                return is_frozen.then(|| refused("agent_move_frozen"));
            }
        }
        let ended = self.asked.ended.get(id);
        if ended.is_some_and(|ended| ended.at == at) {
            return None;
        }
        // The question has left this computer. Rarely the computer still has a trace of the Fonso, and then it says that the
        // Fonso has moved. Otherwise it says the same as about a question that never was.
        let (fonso, ..) = self.open_question(id)?;
        let has_left_something = self.fonsos[fonso].epoch % 3 == 0;
        has_left_something.then(|| refused("agent_move_released"))
    }

    /// The question as this computer has it.
    fn question(&self, at: At, id: &str) -> Option<Value> {
        if let Some((its, record)) = self.asked.for_others.get(id) {
            return (*its == at).then(|| record.clone());
        }
        if let Some((fonso, its, revision)) = self.open_question(id) {
            return (its == at).then(|| self.asked.record(id, revision, fonso));
        }
        let ended = self.asked.ended.get(id).filter(|ended| ended.at == at)?;
        Some(self.asked.ended_record(id, ended))
    }

    /// Ends an open question.
    pub fn end_question(&mut self, id: &str, how: How) {
        let (fonso, at, revision) = self.open_question(id).expect("it's open");
        let fonso = fonso.clone();
        let its = self.fonsos.get_mut(&fonso).expect("it's there");
        its.questions.remove(id);
        self.of_workers.remove(id);
        let ended = Ended {
            at,
            fonso,
            revision,
            how,
        };
        self.asked.ended.insert(id.to_owned(), ended);
    }

    /// A Fonso asks an answered question once more, as when it adds a round to a form.
    pub fn reopen(&mut self, id: &str) -> bool {
        let Some(ended) = self.asked.ended.get(id) else {
            return false;
        };
        if id.starts_with("askw") {
            return false;
        }
        let revision = ended.revision + 1;
        let Some(fonso) = self.fonsos.get_mut(&ended.fonso) else {
            return false;
        };
        fonso.questions.insert(id.to_owned(), revision);
        self.asked.ended.remove(id);
        true
    }

    /// A single reading.
    pub fn looked_at(&mut self, at: At, call: &Call) -> Answer {
        match call.operation {
            "enumerate" | "display.model_names" | "connectors.list" => {
                let (service, known) = match call.operation {
                    "enumerate" => ("entorhinal", &[][..]),
                    "connectors.list" => ("claustrum", &[][..]),
                    _ => ("occipital", &["ids"][..]),
                };
                assert_eq!(call.service, service);
                params(call, known);
                self.asked.vault_lists_read += u32::from(service == "claustrum");
                let answer = self.asked.names.get(call.operation);
                answer.map_or_else(|| refused("unknown_method"), |its| answered(its.clone()))
            }
            "ask.get" => {
                let mut params = params(call, &["requestID", "clientFeatures", "with_recipient"]);
                // Without it, the computer would say that there's no question that went to another Fonso.
                assert_eq!(params.remove("with_recipient"), Some(json!(true)));
                names_what_it_reads_of_questions(params.remove("clientFeatures"));
                let id = text(&params, "requestID");
                answered(self.question(at, &id).unwrap_or_default())
            }
            "consent.get" => {
                let mut params = params(call, &["elicitationId", "clientFeatures"]);
                names_the_features(params.remove("clientFeatures"));
                let id = text(&params, "elicitationId");
                let key = (at, id.clone());
                let open = self.cards.get(&key).map(|card| card.json(&id));
                match open.or_else(|| self.asked.card(at, &id)) {
                    Some(mut card) => {
                        self.serves(at, &mut card);
                        answered(card)
                    }
                    None => refused("elicitation_not_found"),
                }
            }
            "consent.preview_open" => {
                let mut params = params(call, &["elicitationId", "clientFeatures"]);
                names_the_features(params.remove("clientFeatures"));
                let id = text(&params, "elicitationId");
                let card = self.cards.get(&(at, id.clone()));
                match card.and_then(|card| card.text.as_ref()) {
                    Some(text) => answered(
                        json!({"label": "Letter", "text": text, "challenge": challenge_of(&id)}),
                    ),
                    None => refused("elicitation_not_pending"),
                }
            }
            "agent.avatar_read" => {
                let ids = params(call, &["agentIds"]).remove("agentIds");
                let ids: Vec<String> =
                    serde_json::from_value(ids.expect("somebody")).expect("a list of texts");
                assert!((1..=64).contains(&ids.len()), "{} Fonsos", ids.len());
                answered(self.pictures(&ids))
            }
            "fleet.status" => {
                let rows: Vec<Value> = self.fleet(at).into_values().collect();
                answered(json!({"unchanged": false, "token": "t", "agents": rows}))
            }
            "callosum.consent_key_status" => {
                params(call, &[]);
                self.guards.says_which_key(at, &self.asked.own_device)
            }
            "callosum.approval_key_standing" => {
                params(call, &[]);
                Answer::Body(bytes(&self.guards.approval_key_standing(at)))
            }
            "callosum.tap_key_status" => {
                params(call, &[]);
                self.guards
                    .says_which_second_key(at, &self.asked.own_device)
            }
            "permissions.prepare" => self.allowed.prepare(at, call, self.guards.real),
            other => panic!("nobody looks with {other}"),
        }
    }

    /// Does what a change says, and answers it. Everything that has run is noted.
    pub fn change_at(&mut self, at: At, call: &Call) -> Answer {
        let answer = self.does(at, call);
        let is_no = match &answer {
            Answer::Refused { .. } => true,
            Answer::Body(body) => {
                let body: Value = serde_json::from_slice(body).expect("it's JSON");
                // The same yes once more is none of its own.
                body["result"]["ok"] == false
                    || call.operation == "consent.answer"
                        && body["result"]["alreadyAnswered"] == true
            }
        };
        // What the phone tells about its key is nothing that the person does.
        let is_a_guards = ["callosum", "claustrum"].contains(&call.service);
        if !is_no && !is_a_guards {
            let params = serde_json::from_str(&call.params).expect("it's JSON");
            self.asked.done.push((at, call.operation, params));
        }
        answer
    }

    fn does(&mut self, at: At, call: &Call) -> Answer {
        let about = match call.operation {
            "ask.keep_for_later" => "id",
            "ask.persist_answer" | "ask.resolve_user_ask_checked" | "ask.request_clarification" => {
                "requestID"
            }
            _ => "",
        };
        if !about.is_empty() {
            let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
            let id = params[about].as_str().expect("an id");
            if call.operation == "ask.persist_answer" {
                let moment = params["answeredAt"].as_i64().expect("a moment");
                let tried = self.asked.tried.entry((id.to_owned(), moment));
                // On another computer, or when they were lost, the same photos have other ids.
                let mut without_ids = params.clone();
                for photo in without_ids["attachments"]
                    .as_array_mut()
                    .into_iter()
                    .flatten()
                {
                    photo["attachment_id"] = Value::Null;
                }
                tried.or_default().insert(without_ids.to_string());
            }
            if let Some(refusal) = self.refuses_for_a_move(at, id) {
                return refusal;
            }
            // These two say it with an error, and the others in a normal reply.
            let is_an_error = matches!(
                call.operation,
                "ask.keep_for_later" | "ask.request_clarification"
            );
            if is_an_error && self.question(at, id).is_none() {
                return refused("ask_not_found");
            }
            // With notes, it can also be the review that isn't there any more.
            let misses_the_review =
                params.get("reviewRound").is_some() && id.len().is_multiple_of(2);
            if misses_the_review && self.question(at, id).is_none() {
                return refused("review_not_found");
            }
        }
        match call.operation {
            "permissions.revoke" => self.allowed.revoke(at, call),
            "fleet.record_publish" => {
                let key = self
                    .guards
                    .at(at)
                    .key
                    .clone()
                    .expect("it knows the phone's key");
                self.allowed.publish(at, call, key, self.guards.real)
            }
            "ask.persist_answer" => {
                let params = params(
                    call,
                    &[
                        "requestID",
                        "expectedRevision",
                        "answer",
                        "answeredAt",
                        "reviewRound",
                        "attachments",
                    ],
                );
                let words = text(&params, "answer");
                self.with_photos(at, &params, words.clone(), |truth| {
                    truth.settles(at, &params, How::Answered(words))
                })
            }
            "ask.resolve_user_ask_checked" => {
                let params = params(call, &["requestID", "expectedRevision", "at"]);
                self.settles(at, &params, How::Dismissed)
            }
            "ask.request_clarification" => {
                let params = params(call, &["requestID", "requestText", "atMs", "attachments"]);
                let words = text(&params, "requestText");
                self.with_photos(at, &params, words.clone(), |truth| {
                    let id = text(&params, "requestID");
                    if truth.open_question(&id).is_none_or(|(_, its, _)| its != at) {
                        return refused("ask_not_open");
                    }
                    let moment = params["atMs"].as_i64().expect("a moment");
                    let thread = truth.asked.threads.entry(id.clone()).or_default();
                    thread.push((words, moment));
                    let record = truth.question(at, &id).expect("it's open");
                    answered(json!({"requestID": id, "thread": record["thread"]}))
                })
            }
            "ask.keep_for_later" => {
                let params = params(call, &["id", "note"]);
                let id = text(&params, "id");
                if self.open_question(&id).is_none_or(|(_, its, _)| its != at) {
                    return refused("ask_not_open");
                }
                if params.get("note") == Some(&Value::Null) {
                    self.asked.kept.remove(&id);
                } else {
                    self.asked.kept.insert(id.clone(), START);
                }
                let record = self.question(at, &id).expect("it's open");
                answered(json!({"id": id, "kept_for_later": record["kept_for_later"]}))
            }
            "review.create" | "review.round" => self.serves_notes(at, call),
            "consent.answer" => self.decides(at, call),
            "callosum.consent_key_register"
            | "callosum.tap_key_register"
            | "secret.phone_keys_register"
            | "secret.approve"
            | "access.approve" => self.guard_does(at, call),
            "dnd.set" | "dnd.clear" => {
                let params = params(call, &["scope", "until_ms"]);
                let whom = params["scope"]["agent_id"].as_str().unwrap_or_default();
                let key = (at, whom.to_owned());
                if params["scope"]["kind"] == "agent_move" {
                    if call.operation == "dnd.clear" && self.asked.refuse_wake {
                        return refused("operator_required");
                    }
                    let claims = self.asked.asleep.entry(key).or_default();
                    let before = claims.len();
                    if call.operation == "dnd.set" {
                        if !claims.contains(&"person") {
                            claims.push("person");
                        }
                    } else {
                        claims.retain(|claim| *claim == "move");
                    }
                    return answered(json!({"ok": true, "cleared": claims.len() < before,
                        "held": !claims.is_empty(), "held_by": claims.iter().map(|claim| json!({"claim": claim})).collect::<Vec<_>>()}));
                }
                if call.operation == "dnd.set" {
                    let until = params.get("until_ms").and_then(Value::as_i64);
                    self.asked.quiet.insert(key, until);
                } else {
                    self.asked.quiet.remove(&key);
                }
                answered(json!({ "ok": true }))
            }
            "rooms.create" => {
                let params = params(call, &["title", "join_policy", "sendId", "invitees"]);
                let send = text(&params, "sendId");
                let receipt =
                    json!({"roomId": format!("rm_{send}"), "eventId": send, "state": "committed"});
                self.asked.receipt(at, send, receipt)
            }
            "rooms.post" => self.posts(at, call),
            "notice.unmute" => {
                let params = params(call, &["muteId"]);
                answered(json!({ "muteId": params["muteId"] }))
            }
            "session.stop" => {
                let params = params(call, &["harness", "session", "runId", "clientRequestId"]);
                answered(json!({"runId": params["runId"], "state": "stopped"}))
            }
            "notice.read" | "notice.dismiss" => {
                let params = params(call, &["noticeId"]);
                answered(json!({ "id": params["noticeId"] }))
            }
            "rooms.mark_read" => self.reads_a_room(at, call),
            "rooms.signal" => self.agrees(at, call, START),
            "rooms.dismiss_rejected" => {
                let params = params(call, &["roomId", "sendId"]);
                self.asked.settled_posts.insert(text(&params, "sendId"));
                answered(json!({ "dismissed": true }))
            }
            other => panic!("no service has {other}"),
        }
    }

    /// Records an answer or a question back with the photos that it names. Without all of them it isn't recorded.
    fn with_photos(
        &mut self,
        at: At,
        params: &serde_json::Map<String, Value>,
        words: String,
        records: impl FnOnce(&mut Self) -> Answer,
    ) -> Answer {
        let computer = at.to_string();
        let named = params.get("attachments").map(|named| {
            let named = named.as_array().expect("a list");
            assert!(!named.is_empty(), "without photos there's no list");
            let id = |photo: &Value| {
                let name = photo["filename"].as_str().expect("a name");
                assert!(!name.trim().is_empty(), "a photo without a name");
                photo["attachment_id"].as_str().expect("an id").to_owned()
            };
            named.iter().map(id).collect::<Vec<_>>()
        });
        let named = named.unwrap_or_default();
        let ids: Vec<&str> = named.iter().map(String::as_str).collect();
        let (question, now) = (text(params, "requestID"), self.asked.now);
        let request = (at, question.clone(), words.clone(), named.clone());
        if let Some(reply) = self.asked.replies.get(&request) {
            return reply.clone();
        }
        if let Err(code) = self.asked.photos.check(&computer, &ids, now) {
            return refused(code);
        }
        let is_open = self
            .open_question(&question)
            .is_some_and(|(_, its, _)| its == at);
        let is_known = self.question(at, &question).is_some();
        if !ids.is_empty() && !is_open && is_known {
            return refused("ask_not_open");
        }
        let answer = records(self);
        let has_said_no = match &answer {
            Answer::Refused { .. } => true,
            Answer::Body(body) => {
                let body: Value = serde_json::from_slice(body).expect("it's JSON");
                body["result"]["ok"] == false || body["result"]["alreadyAnswered"] == true
            }
        };
        if has_said_no {
            return answer;
        }
        let photos = self.asked.photos.take(&computer, &ids, now);
        let photos = photos.expect("they were just there");
        let is_answer = params.contains_key("answeredAt");
        let moment = if is_answer { "answeredAt" } else { "atMs" };
        self.asked.said.push(Said {
            question: question.clone(),
            is_answer,
            words,
            tapped_at: params[moment].as_i64().expect("a moment"),
            photos: photos.iter().map(|bytes| digest(bytes)).collect(),
        });
        if ids.is_empty() {
            return answer;
        }
        // The reply shows them already.
        let Answer::Body(body) = answer else {
            unreachable!("it wasn't refused");
        };
        let mut body: Value = serde_json::from_slice(&body).expect("it's JSON");
        if is_answer {
            body["result"]["request"] = self.question(at, &question).unwrap_or_default();
        }
        let answer = Answer::Body(bytes(&body));
        self.asked.replies.insert(request, answer.clone());
        answer
    }

    /// A piece of a photo, or another call about one that comes. `None` when the call is about something else.
    pub fn takes_a_photo(
        &mut self,
        at: At,
        call: &Call,
        bytes: (Option<&[u8]>, Option<&[u8]>),
    ) -> Option<Answer> {
        if !Photos::OPERATIONS.contains(&call.operation) {
            return None;
        }
        assert_eq!(call.service, "prefrontal", "{}", call.operation);
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let (now, photos) = (self.asked.now, &mut self.asked.photos);
        Some(
            match photos.answer(&at.to_string(), call.operation, &params, bytes, now) {
                Outcome::Answered(body) => Answer::Body(body.into_bytes()),
                Outcome::Refused { code, .. } => refused(&code),
                other => panic!("a service never says {other:?}"),
            },
        )
    }

    /// An answer to a question, or its dismissal.
    fn settles(&mut self, at: At, params: &serde_json::Map<String, Value>, how: How) -> Answer {
        let id = text(params, "requestID");
        let expected = params["expectedRevision"].as_u64().expect("a revision");
        let say = |truth: &Self, ok: bool, more: Value| {
            let mut body = json!({"ok": ok, "request": truth.question(at, &id)});
            let more = more.as_object().expect("members").clone();
            body.as_object_mut().expect("an object").extend(more);
            answered(body)
        };
        let is_answer = matches!(how, How::Answered(_));
        if let Some((_, its, revision)) = self.open_question(&id) {
            if its != at {
                return answered(json!({"ok": false, "code": "not_found"}));
            }
            if revision != expected {
                return say(self, false, json!({ "code": "ask_revised" }));
            }
            if let How::Answered(words) = &how {
                let answer = (id.clone(), revision, words.clone(), at);
                self.asked.answers.push(answer);
            }
            self.end_question(&id, how);
            if let Some(round) = params.get("reviewRound") {
                self.takes_a_round_with_an_answer(&id, round);
            }
            return say(self, true, json!({ "alreadyAnswered": false }));
        }
        let Some(ended) = self.asked.ended.get(&id).filter(|ended| ended.at == at) else {
            return answered(json!({"ok": false, "code": "not_found"}));
        };
        if ended.how == how && is_answer {
            return say(self, true, json!({ "alreadyAnswered": true }));
        }
        let code = match (&ended.how, is_answer) {
            (How::Answered(_), true) => "conflict",
            (How::Answered(_), false) => "already_answered",
            (_, true) => "canceled",
            (_, false) => "already_resolved",
        };
        say(self, false, json!({ "code": code }))
    }

    /// Whoever has asked with this card takes it back.
    pub fn takes_back(&mut self, at: At, id: &str) -> Card {
        let key = (at, id.to_owned());
        let card = self.cards.remove(&key).expect("it waits");
        let decided = Decided {
            card: card.clone(),
            choice: None,
        };
        self.asked.decided.insert(key, decided);
        card
    }

    /// The card has this answer from now on.
    pub fn settles_a_card(&mut self, at: At, id: &str, choice: &str) -> Answer {
        let key = (at, id.to_owned());
        if let Some(card) = self.cards.remove(&key) {
            let choice = Some((choice.to_owned(), true));
            self.asked.decided.insert(key, Decided { card, choice });
            let card = self.asked.card(at, id);
            return answered(json!({"ok": true, "alreadyAnswered": false, "elicitation": card}));
        }
        let its = self
            .asked
            .decided
            .get(&key)
            .and_then(|it| it.choice.clone());
        let card = self.asked.card(at, id);
        if its.is_some_and(|(its, is_ours)| is_ours && its == choice) {
            return answered(json!({"ok": true, "alreadyAnswered": true, "elicitation": card}));
        }
        answered(json!({"ok": false, "code": "conflict", "elicitation": card}))
    }

    /// What a signed card asks for, also after its end.
    pub fn filed(&self, at: At, id: &str) -> Option<&Filed> {
        let key = (at, id.to_owned());
        let decided = self.asked.decided.get(&key).map(|decided| &decided.card);
        self.cards.get(&key).or(decided)?.signed.as_ref()
    }

    fn decides(&mut self, at: At, call: &Call) -> Answer {
        let its: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let id = its["elicitationId"].as_str().expect("an id");
        if let Some(filed) = self.filed(at, id).cloned() {
            return self.decides_signed(at, call, &filed);
        }
        let known = [
            "elicitationId",
            "choiceId",
            "clientFeatures",
            "userPresence",
            "previewChallenge",
            // A signed yes can come when its card has ended and is forgotten.
            "envelope_b64url",
            "statement",
            "signature_b64url",
            "grantSignatures",
            "grantListSignature",
            "expectedRound",
        ];
        let mut params = params(call, &known);
        names_the_features(params.remove("clientFeatures"));
        let is_signed = known[5..].iter().any(|name| params.contains_key(*name));
        let (id, choice) = (text(&params, "elicitationId"), text(&params, "choiceId"));
        let key = (at, id.clone());
        let Some(card) = self.cards.get(&key) else {
            return match self.asked.card(at, &id) {
                Some(card) => {
                    answered(json!({"ok": false, "code": "conflict", "elicitation": card}))
                }
                None => refused("elicitation_not_found"),
            };
        };
        assert!(!is_signed, "nobody has asked for a signature: {id}");
        let word = params.get("previewChallenge").and_then(Value::as_str);
        if choice != "allow" || card.text.is_none() {
            assert_eq!(word, None, "it belongs only to a yes, and to a text");
        } else if word != Some(&*challenge_of(&id)) {
            return answered(json!({"ok": false, "code": "elicitation_preview_required",
                "elicitation": card.json(&id)}));
        }
        let is_verified = params
            .get("userPresence")
            .is_some_and(|word| word == "verified");
        if card.needs_check && choice == "allow" && !is_verified {
            return answered(json!({"ok": false, "code": "elicitation_presence_required",
                "elicitation": card.json(&id)}));
        }
        let card = self.cards.remove(&key).expect("it was just there");
        let choice = Some((choice, true));
        self.asked.decided.insert(key, Decided { card, choice });
        let card = self.asked.card(at, &id);
        answered(json!({"ok": true, "alreadyAnswered": false, "elicitation": card}))
    }

    fn posts(&mut self, at: At, call: &Call) -> Answer {
        let params = params(call, &["roomId", "sendId", "text", "urgent", "replyToSeq"]);
        let (room, send) = (text(&params, "roomId"), text(&params, "sendId"));
        let is_new = !self.asked.receipts.contains_key(&(at, send.clone()));
        let mut receipt =
            json!({"roomId": room, "eventId": format!("ev_{send}"), "state": "committed"});
        if room == STRICT_ROOM {
            receipt["state"] = "rejected".into();
            receipt["reason"] = "rate_limited".into();
        } else if is_new {
            let words = text(&params, "text");
            let post = (at, room.clone(), send.clone(), words.clone());
            self.asked.posts.push(post);
            let answers = params.get("replyToSeq").and_then(Value::as_u64);
            let is_urgent = params.get("urgent") == Some(&json!(true));
            self.asked.chosen.insert(send.clone(), (answers, is_urgent));
            let own = Own::Post {
                send: send.clone(),
                words,
                at: START,
            };
            self.is_said(at, &room, own);
        }
        self.asked.receipt(at, send, receipt)
    }
}
