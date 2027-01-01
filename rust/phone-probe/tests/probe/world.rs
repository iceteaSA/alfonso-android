//! An account with one computer, on which one Fonso works.

use std::sync::{Arc, Mutex};

use chat_files_fakes::Photos;
use phone_core::chat_outbox::Outcome;
use phone_core::phone_documents::Seen as Seen256;
use phone_net::fakes::{
    Asked, BEHIND, CAN_OFFER, CHATS, Device, FakeComputer, FakeService, Offer, Reply, Seen,
};
use serde_json::{Value, json};
use tokio::runtime::{Builder, Runtime};

use crate::script::Script;
use crate::talk::with_the_sum_of_the_toys;

const ADA: &str = "agent-ada";
/// The page of the web that Ada has made, see [`World::has_a_page`].
pub const PAGE: &str = "/home/ada/site/index.html";

/// Another computer of the person, which this phone isn't paired with.
pub const HOME_PC: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
/// What the first computer calls its machine.
const STUDIO: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// Everything that the app reads, watches and changes here.
pub const OFFERS: [Offer; 41] = [
    Offer::Reads("prefrontal", "ask.list_pending_for_user"),
    Offer::Watches("prefrontal", "ask.watch_pending_for_user"),
    Offer::Reads("prefrontal", "ask.get"),
    Offer::Changes("prefrontal", "ask.persist_answer"),
    Offer::Changes("prefrontal", "ask.resolve_user_ask_checked"),
    Offer::Reads("cingulate", "consent.list_pending"),
    Offer::Watches("cingulate", "consent.watch_pending"),
    Offer::Reads("cingulate", "consent.get"),
    Offer::Reads("cingulate", "consent.preview_open"),
    Offer::Changes("cingulate", "consent.answer"),
    Offer::Reads("prefrontal", "fleet.status"),
    Offer::Watches("prefrontal", "fleet.status_watch"),
    Offer::Reads("entorhinal", "agent.fleet_identity"),
    Offer::Watches("entorhinal", "agent.fleet_identity_watch"),
    Offer::Reads("entorhinal", "agent.where_many"),
    Offer::Watches("entorhinal", "agent.where_watch"),
    Offer::Reads("prefrontal", "rooms.list_for_user"),
    Offer::Watches("prefrontal", "rooms.watch_for_user"),
    Offer::Reads("prefrontal", "notice.list"),
    Offer::Watches("prefrontal", "notice.watch"),
    Offer::Changes("prefrontal", "notice.read"),
    Offer::Changes("prefrontal", "notice.dismiss"),
    Offer::Reads("prefrontal", "board.state"),
    Offer::Watches("prefrontal", "board.versions_watch"),
    Offer::Reads("callosum", "callosum.own_proof_read"),
    Offer::Reads("prefrontal", "operator.file_read"),
    Offer::Reads("prefrontal", "operator.file_read_range"),
    Offer::Changes("prefrontal", "page.bundle"),
    Offer::Reads("prefrontal", "artifact.stat"),
    Offer::Reads("prefrontal", "artifact.read_range"),
    Offer::Reads("prefrontal", "artifact.list_for_user"),
    Offer::Reads("prefrontal", "review.list"),
    Offer::Changes("prefrontal", "ask.request_clarification"),
    Offer::Changes("prefrontal", "attachment.begin"),
    Offer::Takes("prefrontal", "attachment.append", 1024 * 1024),
    Offer::Reads("prefrontal", "attachment.status"),
    Offer::Changes("prefrontal", "attachment.commit"),
    Offer::Reads("occipital", "session.chat_read"),
    Offer::Changes("occipital", "session.chat_take_back"),
    Offer::Changes("occipital", "session.stop"),
    Offer::Watches("occipital", "session.chat_watch"),
];

/// What waits on the computer.
#[derive(Default)]
struct Waits {
    question: Option<Value>,
    approval: Option<Value>,
    /// The text of the approval that has to be read first, if the computer opens it.
    text: Option<String>,
    is_unproven: bool,
    /// The bytes of the photos that came with the answer, and with the question back.
    photos: Vec<Vec<u8>>,
    photos_back: Vec<Vec<u8>>,
}

pub struct World {
    pub service: FakeService,
    pub computer: FakeComputer,
    waits: Arc<Mutex<Waits>>,
    // The runtime goes last.
    runtime: Runtime,
}

/// What a watch says when it begins.
fn begins(operation: &str) -> Option<Value> {
    let cursor = json!({"incarnation": "a", "scope": "s", "seq": 1});
    Some(match operation {
        "agent.fleet_identity_watch" | "agent.where_watch" => json!({"changed": true}),
        "consent.watch_pending" => json!({"type": "reread"}),
        "ask.watch_pending_for_user" | "rooms.watch_for_user" | "notice.watch" => {
            json!({"kind": "resync", "asOf": {"incarnation": "a", "seq": 1}, "cursor": cursor})
        }
        "fleet.status_watch" => {
            json!({"kind": "resync", "cursor": "a:1", "final": true, "agents": [fleet_row()]})
        }
        _ => return None,
    })
}

fn fleet_row() -> Value {
    let session = json!({"harness": "opencode", "session": "ses-1", "state": "active"});
    let board = json!({"statusText": "Says hello", "lanes": [], "truncated": false});
    json!({"agentId": ADA, "activity": "busy", "residence": session, "board": board})
}

pub fn sum_of(bytes: &[u8]) -> String {
    let Ok(seen) = Seen256::read(&mut &*bytes);
    seen.sha256().to_owned()
}

fn says(body: &Value) -> Reply {
    Reply::Body(body.to_string().into_bytes())
}

impl World {
    pub fn new() -> Self {
        let mut runtime = Builder::new_multi_thread();
        let runtime = runtime.worker_threads(1).enable_all().build();
        let runtime = runtime.expect("a runtime");
        let service = FakeService::start(runtime.handle());
        let computer = FakeComputer::start(runtime.handle());
        computer.calls_its_machine(STUDIO);
        service.lists(&[Device::new(computer.key(), "studio")]);
        computer.offers(&[&OFFERS[..], &CHATS[..], &BEHIND[..]].concat());
        let name =
            json!({"agentId": ADA, "displayName": "Ada", "tag": "", "labels": [], "role": "head"});
        let place = json!({
            "agent_id": ADA, "known": true, "stale": false, "epoch": 1, "cut_id": null,
            "status": "held_here", "holder": "box", "holder_box": "box", "holder_name": "studio",
            "read_at_ms": 700,
        });
        let names = json!({"result": {
            "generation": 1, "incarnation": "a", "token": "a:1", "logPosition": 1,
            "unchanged": false, "agents": [name],
        }});
        let bodies = [
            (
                "fleet.status",
                json!({"unchanged": false, "token": "a:1", "agents": [fleet_row()]}),
            ),
            ("agent.fleet_identity", names),
            ("agent.where_many", json!({"result": {"agents": [place]}})),
            ("rooms.list_for_user", json!({"rooms": []})),
            (
                "callosum.own_proof_read",
                json!({"result": {"state": "no_proof", "reason": null}}),
            ),
        ];
        for (operation, body) in bodies {
            computer.answers(operation, move |_| says(&body));
        }
        let its = computer.clone();
        runtime.spawn(async move {
            let mut read = 0;
            loop {
                its.until(|log| log.len() > read).await;
                for seen in its.log().drain(read..) {
                    read += 1;
                    if let Seen::Watch(_, _, operation, _) = seen
                        && let Some(notice) = begins(&operation)
                    {
                        its.notify(&operation, notice.to_string().as_bytes());
                    }
                }
            }
        });
        let world = Self {
            service,
            computer,
            waits: Arc::default(),
            runtime,
        };
        world.answers_for_the_person();
        world
    }

    /// The services for questions and approvals, with as much sense as one of each needs.
    fn answers_for_the_person(&self) {
        let list = |waits: &Arc<Mutex<Waits>>, of: fn(&Waits) -> &Option<Value>| {
            let waits = waits.clone();
            move || -> Vec<Value> { of(&waits.lock().unwrap()).clone().into_iter().collect() }
        };
        let is_open = |row: &Value| row["state"] == "pending" || row.get("revision").is_some();
        let is_open = move |row: &Value| {
            is_open(row) && row.get("answer").is_none() && row.get("canceledAt").is_none()
        };
        let questions = list(&self.waits, |its| &its.question);
        self.computer
            .answers("ask.list_pending_for_user", move |_| {
                says(&questions().into_iter().filter(is_open).collect())
            });
        let approvals = list(&self.waits, |its| &its.approval);
        self.computer.answers("consent.list_pending", move |_| {
            let rows: Vec<Value> = approvals().into_iter().filter(is_open).collect();
            says(&json!({"result": {"records": rows, "revision": format!("a:{}", rows.len())}}))
        });
        for (operation, of) in [
            (
                "ask.get",
                (|its| &its.question) as fn(&Waits) -> &Option<Value>,
            ),
            ("consent.get", |its| &its.approval),
        ] {
            let row = list(&self.waits, of);
            self.computer
                .answers(operation, move |_| says(&json!({"result": row().first()})));
        }
        let photos = Arc::new(Mutex::new(Photos::default()));
        for operation in Photos::OPERATIONS {
            let photos = photos.clone();
            self.computer.answers(operation, move |asked| {
                let body: Value = serde_json::from_slice(&asked.body).unwrap();
                let bytes = (asked.bytes.as_deref(), None);
                let mut photos = photos.lock().unwrap();
                let params = with_the_sum_of_the_toys(body["params"].clone());
                match photos.answer(ADA, operation, &params, bytes, 0) {
                    Outcome::Answered(body) => Reply::Body(body.into_bytes()),
                    other => panic!("the photos of a test are good: {other:?}"),
                }
            });
        }
        // The photos that a call names, which are its own from now on.
        let takes = move |params: &Value| {
            let named = params["attachments"].as_array();
            let ids = named.into_iter().flatten();
            let ids: Vec<&str> = ids
                .map(|its| its["attachment_id"].as_str().unwrap())
                .collect();
            let taken = photos.lock().unwrap().take(ADA, &ids, 0);
            taken.expect("they were brought before")
        };
        let (waits, brought) = (self.waits.clone(), takes.clone());
        self.computer
            .answers("ask.request_clarification", move |asked| {
                let body: Value = serde_json::from_slice(&asked.body).unwrap();
                let params = &body["params"];
                let mut waits = waits.lock().unwrap();
                waits.photos_back = brought(params);
                let line =
                    json!({"who": "user", "text": params["requestText"], "atMs": params["atMs"]});
                let row = waits.question.as_mut().expect("it was asked");
                row["thread"] = json!([line]);
                says(&json!({"result": {"requestID": "ask_1", "thread": row["thread"]}}))
            });
        for operation in ["ask.persist_answer", "ask.resolve_user_ask_checked"] {
            let (waits, brought) = (self.waits.clone(), takes.clone());
            self.computer.answers(operation, move |asked| {
                let body: Value = serde_json::from_slice(&asked.body).unwrap();
                let mut waits = waits.lock().unwrap();
                waits.photos = brought(&body["params"]);
                let count = waits.photos.len();
                let row = waits.question.as_mut().expect("it was asked");
                if count > 0 {
                    let photo = json!({"kind": "file", "mime": "image/png", "sealed": true});
                    row["answerAttachments"] = vec![photo; count].into();
                }
                if let Some(answer) = body["params"].get("answer") {
                    row["answer"] = answer.clone();
                    row["answeredAt"] = row["askedAt"].clone();
                } else {
                    row["canceledAt"] = row["askedAt"].clone();
                    row["resolution"] = "dismissed".into();
                }
                says(&json!({"result": {"ok": true, "alreadyAnswered": false, "request": row}}))
            });
        }
        let waits = self.waits.clone();
        self.computer.answers("consent.preview_open", move |_| {
            match &waits.lock().unwrap().text {
                Some(text) => says(&json!({"result": {
                    "label": "Letter", "text": text, "challenge": "word-of-the-text",
                }})),
                None => Reply::Refused("elicitation_operator_required", Value::Null),
            }
        });
        let waits = self.waits.clone();
        self.computer.answers("consent.answer", move |asked| {
            let body: Value = serde_json::from_slice(&asked.body).unwrap();
            let mut waits = waits.lock().unwrap();
            let is_yes = body["params"]["choiceId"] == "allow";
            if is_yes && waits.is_unproven {
                return Reply::Refused("peer_build_not_production", Value::Null);
            }
            let has_text = waits.text.is_some();
            let card = waits.approval.as_mut().expect("it was asked");
            let word = body["params"].get("previewChallenge");
            assert_eq!(word.is_some(), is_yes && has_text);
            if let Some(card) = card.as_object_mut() {
                card.remove("transientPreview");
            }
            card["state"] = "answered".into();
            card["answeredChoiceId"] = body["params"]["choiceId"].clone();
            card["answeredAtMs"] = card["createdAtMs"].clone();
            says(&json!({"result": {"ok": true, "alreadyAnswered": false, "elicitation": card}}))
        });
    }

    /// Ada has made a page with a script beside it. Its computer seals it into artifacts: the page, the script, and their list.
    pub fn has_a_page(&self) {
        let page = b"<p>Numbers</p>".to_vec();
        let script = b"draw()".to_vec();
        let listed = |id: &str, mime: &str, bytes: &[u8]| json!({ "artifact": id, "mime": mime, "size": bytes.len(), "sha256": sum_of(bytes) });
        let left_out = json!([{ "path": "gone.css", "reason": "missing" }]);
        let list = json!({
            "version": 1, "entry": "index.html", "omitted": left_out, "network": "yes",
            "files": {
                "index.html": listed("art_page0001", "text/html", &page),
                "my app.js": listed("art_script01", "text/javascript", &script),
            },
            "agent": ADA, "session": {"harness": "opencode", "session": "ses-1"},
            "created_at_ms": 1_797_000_000_000_i64,
        });
        let list = list.to_string().into_bytes();
        let read = json!({"result": {
            "bytesB64": "PHA+TnVtYmVyczwvcD4=", "size": page.len(), "sha256": sum_of(&page),
            "offset": 0, "nextOffset": page.len(), "eof": true,
        }});
        self.computer.answers("operator.file_read", move |asked| {
            let body: Value = serde_json::from_slice(&asked.body).unwrap();
            match body["params"]["path"] == PAGE {
                true => says(&read),
                false => Reply::Refused("file_missing", Value::Null),
            }
        });
        let bundle = json!({"result": {
            "bundle": "art_list0001", "entry": "index.html", "files": 2,
            "bytes": page.len() + script.len(), "omitted": left_out, "reused": false,
        }});
        self.computer.answers("page.bundle", move |asked| {
            let body: Value = serde_json::from_slice(&asked.body).unwrap();
            let params = json!({"harness": "opencode", "session": "ses-1", "path": PAGE});
            assert_eq!(body["params"], params, "it's read with Ada's rights");
            says(&bundle)
        });
        let artifacts = Arc::new([
            ("art_page0001", page),
            ("art_script01", script),
            ("art_list0001", list),
            ("art_00000001", crate::talk::picture(7, 5_000)),
        ]);
        let find = move |asked: &Asked| {
            let body: Value = serde_json::from_slice(&asked.body).unwrap();
            let mut all = artifacts.iter();
            let found = all.find(|(id, _)| body["params"]["artifactId"] == *id);
            found.expect("it's one of them").1.clone()
        };
        let its = find.clone();
        self.computer.answers("artifact.stat", move |asked| {
            let bytes = its(asked);
            says(&json!({"result": {
                "size": bytes.len(), "sealed": true, "sha256": sum_of(&bytes), "title": "index.html",
                "mime": "application/octet-stream",
            }}))
        });
        self.computer
            .answers("artifact.read_range", move |asked| Reply::Body(find(asked)));
    }

    /// Ada has made pictures, and has answered a note on a file. Of the pictures the computer gives one at a time.
    pub fn has_artifacts(&self) {
        let params = |asked: &Asked| {
            let body: Value = serde_json::from_slice(&asked.body).unwrap();
            body["params"].clone()
        };
        let review = json!({
            "id": "rv_beds", "agentId": ADA, "askId": null, "title": "beds.md",
            "subject": {"kind": "file", "computer": "box", "path": "/home/ada/beds.md"},
            "createdAtMs": 1_797_000_000_000_i64, "updatedAtMs": 1_797_000_060_000_i64,
            "notes": 2, "openNotes": 1, "agentReplies": 1, "lastAgentReplyAtMs": 1_797_000_060_000_i64,
        });
        self.computer.answers("review.list", move |asked| {
            assert_eq!(params(asked), json!({"agent": ADA, "limit": 50}));
            says(&json!({"result": {"reviews": [review], "nextCursor": null}}))
        });
        self.computer
            .answers("artifact.list_for_user", move |asked| {
                let params = params(asked);
                assert_eq!(
                    (&params["agentId"], &params["limit"]),
                    (&json!(ADA), &json!(50))
                );
                let is_first = params.get("cursor").is_none();
                let id = if is_first {
                    "art_00000002"
                } else {
                    "art_00000001"
                };
                let picture = json!({
                    "artifact_id": id, "agentId": ADA, "title": "Beds.png", "kind": "file",
                    "mime": "image/png", "byte_count": 412_000, "sealed": true,
                    "created_at": 1_797_000_000_000_i64, "origin": "published",
                    "copies": [{"artifactId": id}],
                });
                let next = is_first.then_some("way");
                says(&json!({"result": {"items": [picture], "nextCursor": next}}))
            });
    }

    /// Ada can move to another computer. The person says no to the first start and yes to the second one, and a stop is done at the next look.
    pub fn has_moves(&self) {
        const CUT: &str = "00000000000000000000000000000001";
        self.computer.offers_also(&[
            Offer::Reads("entorhinal", "agent.archive_targets"),
            Offer::Changes("entorhinal", "agent.move"),
            Offer::Changes("entorhinal", "agent.move_abort"),
            Offer::Reads("entorhinal", "agent.move_status"),
            Offer::Reads("entorhinal", "agent.moves"),
        ]);
        let params = |asked: &Asked| {
            let body: Value = serde_json::from_slice(&asked.body).unwrap();
            body["params"].clone()
        };
        let target = |member: &str, name: &str| json!({"box": member, "name": name, "can_take": true, "reasons": []});
        let targets = json!([target(STUDIO, "studio"), target(HOME_PC, "home-pc")]);
        self.computer.answers("agent.archive_targets", move |_| {
            says(&json!({"result": {"agent_id": ADA, "targets": targets}}))
        });
        // The move, as the computer has written it down.
        let moves: Arc<Mutex<Option<Value>>> = Arc::default();
        let its = moves.clone();
        self.computer.answers("agent.where_many", move |_| {
            let its = its.lock().unwrap();
            let open = its.as_ref().filter(|its| its["step"] != "aborted");
            let mut place = json!({
                "agent_id": ADA, "known": true, "stale": false, "epoch": 1, "cut_id": null,
                "status": "held_here", "holder": STUDIO, "holder_box": STUDIO,
                "holder_name": "studio", "read_at_ms": 700,
            });
            if let Some(its) = open {
                place["moving"] = json!({"cut_id": CUT, "side": "source", "step": its["step"],
                    "peer": HOME_PC, "peer_name": "home-pc"});
            }
            says(&json!({"result": {"agents": [place]}}))
        });
        let (its, watched, mut starts) = (moves.clone(), self.computer.clone(), 0);
        self.computer.answers("agent.move", move |asked| {
            starts += 1;
            if starts == 1 {
                return Reply::Refused("operator_declined", Value::Null);
            }
            let params = params(asked);
            assert_eq!((&params["agent_id"], &params["to"]), (&json!(ADA), &json!(HOME_PC)));
            *its.lock().unwrap() = Some(json!({
                "cut_id": CUT, "agent_id": ADA, "side": "source", "step": "exported", "peer": HOME_PC,
                "peer_name": "home-pc", "request_key": params["request_key"], "hold": null,
                "abort_requested": null, "reason": null, "detail": null,
            }));
            watched.notify("agent.where_watch", br#"{"changed":true}"#);
            says(&json!({"result": {"cut_id": CUT, "step": "preparing"}}))
        });
        let its = moves.clone();
        self.computer.answers("agent.move_abort", move |asked| {
            assert_eq!(params(asked)["cut_id"], CUT);
            let mut its = its.lock().unwrap();
            let its = its.as_mut().expect("it moves");
            its["abort_requested"] = json!({"reason": "operator", "detail": null});
            says(&json!({"result": its}))
        });
        let (its, watched) = (moves.clone(), self.computer.clone());
        self.computer.answers("agent.move_status", move |_| {
            let mut its = its.lock().unwrap();
            let its = its.as_mut().expect("it moves");
            if !its["abort_requested"].is_null() {
                (its["step"], its["reason"]) = ("aborted".into(), "operator".into());
                its["abort_requested"] = Value::Null;
                watched.notify("agent.where_watch", br#"{"changed":true}"#);
            }
            says(&json!({"result": its}))
        });
        self.computer.answers("agent.moves", move |_| {
            let all: Vec<Value> = moves.lock().unwrap().iter().cloned().collect();
            says(&json!({"result": {"moves": all}}))
        });
    }

    /// How often this operation was called.
    pub fn count(&self, operation: &str) -> usize {
        let is_it =
            |seen: &&Seen| matches!(seen, Seen::Call(asked) if asked.operation == operation);
        self.computer.log().iter().filter(is_it).count()
    }

    /// Ada asks something.
    pub fn has_a_question(&self) {
        let question = json!({
            "requestID": "ask_1", "question": "Where shall I put the example?", "revision": 1,
            "askerAgentID": ADA, "blocking": false, "askedAt": 1_797_000_000_000_i64,
            "answerKind": "single", "purpose": "general",
            "options": [{"label": "Garden"}, {"label": "Kitchen"}], "answerPhotos": true,
        });
        self.waits.lock().unwrap().question = Some(question);
    }

    /// Something wants to be allowed, by the person themselves.
    pub fn has_an_approval(&self) {
        let card = json!({
            "elicitationId": "el_1", "state": "pending", "title": "Water the garden",
            "prompt": "May I water the garden?",
            "kind": "consent", "createdAtMs": 1_797_000_000_000_i64,
            "requesterLabel": "reserved:example", "requesterName": "Garden Helper",
            "subject": {"agentId": ADA, "headAgentId": ADA},
            "options": [
                {"id": "allow", "label": "Allow once", "effect": "grant"},
                {"id": "deny", "label": "Not now", "effect": "decline"},
            ],
            "requirePresence": true,
        });
        self.waits.lock().unwrap().approval = Some(card);
    }

    /// That approval has a text of this size to read first. `None` instead of the text if the computer doesn't open it.
    pub fn has_a_text(&self, size: usize, text: Option<&str>) {
        let mut waits = self.waits.lock().unwrap();
        waits.text = text.map(str::to_owned);
        let card = waits.approval.as_mut().expect("it was asked");
        card["transientPreview"] = json!({"label": "Letter", "bytes": size});
    }

    /// From now on the computer takes no yes from this phone, because nothing proves that it runs the genuine app. It still takes a
    /// no.
    pub fn takes_only_a_no(&self) {
        self.waits.lock().unwrap().is_unproven = true;
    }

    /// What was answered.
    pub fn was_answered(&self) -> (Value, Value) {
        let waits = self.waits.lock().unwrap();
        let of = |row: &Option<Value>, name: &str| {
            row.as_ref().map_or(Value::Null, |its| its[name].clone())
        };
        (
            of(&waits.question, "answer"),
            of(&waits.approval, "answeredChoiceId"),
        )
    }

    /// The bytes of the photos that came with the answer, and with the question back.
    pub fn got_photos(&self) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
        let waits = self.waits.lock().unwrap();
        (waits.photos.clone(), waits.photos_back.clone())
    }

    /// The members of a "join" with a new sign-in.
    pub fn sign_in(&self) -> Value {
        let (token, context) = self.service.signs_somebody_in();
        json!({
            "control_url": self.service.url(), "account_id": phone_net::fakes::ACCOUNT,
            "account_token": token, "signin_context": context, "device_name": "Test app",
        })
    }

    /// Pairs the way a person does: the computer shows a code, the phone the words, the person types them, the computer accepts
    /// them, and the person says so on the phone.
    pub fn pairs(&self, script: &mut Script) -> Value {
        let id = self.begins_to_pair(script);
        self.finishes_to_pair(script, id)
    }

    /// The same from the words on.
    pub fn finishes_to_pair(&self, script: &mut Script, id: u64) -> Value {
        let words = script.hears(id, "words");
        let words: [String; 4] = serde_json::from_value(words).expect("four words");
        assert!(
            self.computer.types(&words),
            "they are the same on both sides"
        );
        script.does("pair_confirm", json!({"pair": id, "accepted": true}));
        script.end(id).expect("it's paired")
    }

    /// Another computer of the account. The first one can offer it to a phone.
    pub fn has_another(&self, name: &str) -> FakeComputer {
        let other = FakeComputer::start(self.runtime.handle());
        other.offers(&OFFERS);
        self.computer.offers_also(&CAN_OFFER);
        self.service.relays_to(&other);
        self.service.lists(&[
            Device::new(self.computer.key(), "studio"),
            Device::new(other.key(), name).on_relay(),
        ]);
        other
    }

    pub fn begins_to_pair(&self, script: &mut Script) -> u64 {
        let code = self.computer.shows_code();
        let addresses = [self.computer.address()];
        script.asks("pair", json!({"code": code, "addresses": addresses}))
    }
}
