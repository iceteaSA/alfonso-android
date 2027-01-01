//! A computer in memory. It answers with real bodies, by the rules of the real services: a watch goes on from its cursor,
//! says `resync` when it can't, and sends every change.
//!
//! It's strict: a call that the real services would refuse as malformed is a failure of the test.

use std::collections::{BTreeMap, BTreeSet};

use phone_core::phone_permissions::Why;
use phone_core::{Call, Refusal, RefusalDetail, Said, WatchId};
use serde_json::{Map, Value, json};

use crate::truth::{At, Truth};

/// What a service lists. Each has its own way to say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Service {
    Questions,
    Approvals,
    Fleet,
    Names,
    Places,
    Rooms,
    OwnProof,
    /// The keys with which it signs its alerts. The world has them.
    SenderKeys,
    /// The boards. Each is asked for by itself, so it isn't among the lists.
    Board,
    /// The histories, see `histories`.
    Details,
    /// One room with its posts.
    Room,
    /// What the pictures are drawn from. It's asked for by a look.
    Pictures,
    /// What may be done without asking, see `allowed`.
    Permissions,
}

pub const WATCHED: [Service; 6] = [
    Service::Questions,
    Service::Approvals,
    Service::Fleet,
    Service::Names,
    Service::Places,
    Service::Rooms,
];

pub const EVERY: [Service; 8] = [
    Service::Questions,
    Service::Approvals,
    Service::Fleet,
    Service::Names,
    Service::Places,
    Service::Rooms,
    Service::OwnProof,
    Service::SenderKeys,
];

/// How many approvals fit on a page.
const CARDS_ON_A_PAGE: usize = 3;

/// One service with what it has told so far.
struct Told {
    rows: BTreeMap<String, Value>,
    /// In which change each row became what it is, also those that are gone.
    changed_in: BTreeMap<String, u64>,
    /// How many changes there were.
    changes: u64,
    /// How often the service has looked at its list.
    looks: u64,
    /// The changes before this one are forgotten.
    known_since: u64,
}

pub struct Computer {
    pub at: At,
    /// The run of its services. Another one knows nothing of the cursors of the last.
    run: u64,
    told: BTreeMap<Service, Told>,
    pub watches: BTreeMap<WatchId, Service>,
    /// For the watch of a board, whose it is, and what was said last.
    boards: BTreeMap<WatchId, (String, Value)>,
    board_notices: u64,
    pub talks: BTreeMap<WatchId, crate::talks::Told>,
    /// A resync of the fleet comes in two parts.
    pub splits: bool,
    /// It can leave the whole requests out of a history.
    pub knows_omit: bool,
    /// The cards that have ended, as the watch tells them.
    ended: BTreeMap<String, Value>,
    /// What time it is here, for the notices about signed cards.
    clock: i64,
    /// What a notice about each card that waits says of one signature for several things.
    takes_lists: BTreeMap<String, bool>,
}

pub fn service_of(call: &Call) -> (Service, bool) {
    let (owner, service, watches) = match call.operation {
        "ask.list_pending_for_user" => ("prefrontal", Service::Questions, false),
        "ask.watch_pending_for_user" => ("prefrontal", Service::Questions, true),
        "consent.list_pending" => ("cingulate", Service::Approvals, false),
        "consent.watch_pending" => ("cingulate", Service::Approvals, true),
        "fleet.status" => ("prefrontal", Service::Fleet, false),
        "fleet.status_watch" => ("prefrontal", Service::Fleet, true),
        "agent.fleet_identity" => ("entorhinal", Service::Names, false),
        "agent.fleet_identity_watch" => ("entorhinal", Service::Names, true),
        "agent.where_many" => ("entorhinal", Service::Places, false),
        "agent.where_watch" => ("entorhinal", Service::Places, true),
        "rooms.list_for_user" => ("prefrontal", Service::Rooms, false),
        "rooms.watch_for_user" => ("prefrontal", Service::Rooms, true),
        "rooms.read_for_user" => ("prefrontal", Service::Room, false),
        "rooms.posts_watch" => ("prefrontal", Service::Room, true),
        "board.state" => ("prefrontal", Service::Board, false),
        "board.versions_watch" => ("prefrontal", Service::Board, true),
        "agent.details" | "work.row" => ("prefrontal", Service::Details, false),
        "agent.avatar_read" => ("entorhinal", Service::Pictures, false),
        "callosum.own_proof_read" => ("callosum", Service::OwnProof, false),
        "push.sender_keys" => ("prefrontal", Service::SenderKeys, false),
        "permissions.list_all" => ("cingulate", Service::Permissions, false),
        other => panic!("nobody offers {other}"),
    };
    assert_eq!(call.service, owner, "{} is somewhere else", call.operation);
    (service, watches)
}

/// The parameters of a call. One with a name that the service doesn't know is refused as a whole.
pub fn params(call: &Call, known: &[&str]) -> Map<String, Value> {
    let params: Value = serde_json::from_str(&call.params).expect("the parameters are JSON");
    let Value::Object(params) = params else {
        panic!("the parameters of {} are no object", call.operation);
    };
    for name in params.keys() {
        assert!(
            known.contains(&name.as_str()),
            "{}: {name}?",
            call.operation
        );
    }
    params
}

/// Every call about approvals says what the app can show, and always the same.
pub fn names_the_features(features: Option<Value>) {
    let all = json!(
        [
            phone_core::phone_approval::CLIENT_FEATURES.as_slice(),
            &["folder-choice"]
        ]
        .concat()
    );
    assert_eq!(features, Some(all), "the features");
}

/// The same for questions. A reading that names something else than the list would seem to change the open page.
pub fn names_what_it_reads_of_questions(features: Option<Value>) {
    let all = json!(["hire-change-titles"]);
    assert_eq!(features, Some(all), "what it reads of questions");
}

pub fn bytes(body: &Value) -> Vec<u8> {
    body.to_string().into_bytes()
}

impl Computer {
    pub fn new(at: At, truth: &Truth) -> Self {
        let mut computer = Self {
            at,
            run: 1,
            told: BTreeMap::new(),
            watches: BTreeMap::new(),
            boards: BTreeMap::new(),
            board_notices: 0,
            talks: BTreeMap::new(),
            splits: false,
            knows_omit: true,
            ended: BTreeMap::new(),
            clock: 0,
            takes_lists: BTreeMap::new(),
        };
        for service in WATCHED {
            let rows = computer.list(service, truth);
            let changed_in = rows.keys().map(|id| (id.clone(), 1)).collect();
            let told = Told {
                rows,
                changed_in,
                changes: 1,
                looks: 1,
                known_since: 0,
            };
            computer.told.insert(service, told);
        }
        computer
    }

    /// The services start anew. Their watches are over, and nobody knows a cursor from before.
    pub fn restart(&mut self) {
        self.run += 1;
        self.watches.clear();
        for told in self.told.values_mut() {
            told.known_since = told.changes;
        }
    }

    fn list(&self, service: Service, truth: &Truth) -> BTreeMap<String, Value> {
        match service {
            Service::Questions => truth.questions(self.at),
            Service::Approvals => truth.cards(self.at),
            Service::Fleet => truth.fleet(self.at),
            Service::Names => truth.names(),
            Service::Places => truth.places(self.at),
            Service::Rooms => truth.rooms(self.at),
            Service::OwnProof
            | Service::SenderKeys
            | Service::Board
            | Service::Details
            | Service::Room
            | Service::Pictures
            | Service::Permissions => BTreeMap::new(),
        }
    }

    /// Looks at the truth. Returns what the open watches have to say about it, each notice with its watch.
    pub fn look(&mut self, truth: &Truth) -> Vec<(WatchId, Service, Vec<u8>)> {
        let mut notices = Vec::new();
        self.clock = truth.guards.clock(self.at);
        let here = truth.cards.iter().filter(|((at, _), _)| *at == self.at);
        self.takes_lists = here
            .filter_map(|((_, id), card)| {
                let word = truth.guards.takes_a_list(self.at, card.signed.as_ref()?)?;
                Some((id.clone(), word))
            })
            .collect();
        self.boards
            .retain(|watch, _| self.watches.contains_key(watch));
        for (watch, (fonso, told)) in &mut self.boards {
            let now = board_entry(self.at, fonso, truth);
            if *told != now {
                self.board_notices += 1;
                let notice = board_notice(&now, self.run, self.board_notices, false);
                notices.push((*watch, Service::Board, bytes(&notice)));
                *told = now;
            }
        }
        notices.extend(self.talks_go_on(truth));
        for service in WATCHED {
            let rows = self.list(service, truth);
            let told = self.told.get_mut(&service).expect("every service is there");
            if told.rows == rows {
                continue;
            }
            let before = told.changes;
            let ids: BTreeSet<&String> = told.rows.keys().chain(rows.keys()).collect();
            let changed: Vec<String> = (ids.into_iter())
                .filter(|id| told.rows.get(*id) != rows.get(*id))
                .cloned()
                .collect();
            // The approvals count each card, the others each look that finds something.
            if service == Service::Approvals {
                for id in changed {
                    told.changes += 1;
                    told.changed_in.insert(id, told.changes);
                }
            } else {
                told.changes += 1;
                for id in changed {
                    told.changed_in.insert(id, told.changes);
                }
            }
            if service == Service::Approvals {
                let gone = told.rows.keys().filter(|id| !rows.contains_key(*id));
                let gone = gone.filter_map(|id| Some((id.clone(), truth.asked.card(self.at, id)?)));
                self.ended.extend(gone);
            }
            told.rows = rows;
            let watches = self.watches.iter().filter(|(_, its)| **its == service);
            for watch in watches.map(|(watch, _)| *watch).collect::<Vec<_>>() {
                for notice in self.since(service, before) {
                    notices.push((watch, service, bytes(&notice)));
                }
            }
        }
        notices
    }

    /// The notices that lead from this change to now.
    fn since(&mut self, service: Service, before: u64) -> Vec<Value> {
        let run = format!("{:032x}", self.run);
        let clock = self.clock;
        let told = self.told.get_mut(&service).expect("every service is there");
        let changed: Vec<(&String, u64)> = (told.changed_in.iter())
            .filter(|(_, change)| **change > before)
            .map(|(id, change)| (id, *change))
            .collect();
        let ids: Vec<&String> = told.rows.keys().collect();
        let changes = told.changes;
        if changed.is_empty() {
            return Vec::new();
        }
        told.looks += 1;
        let looks = told.looks;
        match service {
            Service::Names | Service::Places => vec![json!({"changed": true})],
            Service::Questions => {
                let rows = changed.iter().filter_map(|(id, _)| told.rows.get(*id));
                let rows: Vec<Value> =
                    (rows.map(|row| json!({"row": row, "version": looks}))).collect();
                vec![json!({
                    "kind": "changes", "changed": rows, "ids": ids,
                    "asOf": {"incarnation": run, "seq": looks},
                    "cursor": {"incarnation": run, "scope": "s", "seq": changes},
                })]
            }
            Service::Rooms => {
                let row = |(id, change): &(&String, u64)| {
                    Some(json!({"row": told.rows.get(*id)?, "version": change}))
                };
                let rows: Vec<Value> = changed.iter().filter_map(row).collect();
                vec![json!({
                    "kind": "changes", "changed": rows, "ids": ids, "removed": [],
                    "cursor": {"incarnation": run, "scope": "s", "seq": changes},
                })]
            }
            Service::Fleet => {
                let row = |(id, _): &(&String, u64)| {
                    let gone = || json!({"agentId": id, "removed": true});
                    told.rows.get(*id).cloned().unwrap_or_else(gone)
                };
                let rows: Vec<Value> = changed.iter().map(row).collect();
                let cursor = format!("{run}:{changes}");
                vec![json!({"kind": "changes", "cursor": cursor, "final": true, "agents": rows})]
            }
            Service::Approvals => {
                let mut changed = changed;
                changed.sort_by_key(|(_, change)| *change);
                let notice = |(id, change): (&String, u64)| {
                    let cursor = json!({"instance": run, "version": change});
                    // One that has ended comes once more as a card, and that is how the phone hears how.
                    match told.rows.get(id).or(self.ended.get(id)) {
                        Some(card) => {
                            let mut card = card.clone();
                            if card["title"] == "UNSIGNED title" {
                                card["servedAtMs"] = clock.into();
                            }
                            if let Some(word) = self.takes_lists.get(id) {
                                card["signatureList"] = (*word).into();
                            }
                            json!({"type": "changed", "card": card, "cursor": cursor})
                        }
                        None => {
                            json!({"type": "removed", "elicitation_id": id, "cursor": cursor})
                        }
                    }
                };
                changed.into_iter().map(notice).collect()
            }
            Service::Board | Service::Details | Service::Room | Service::Pictures => {
                unreachable!("it has no list")
            }
            Service::OwnProof | Service::SenderKeys | Service::Permissions => {
                unreachable!("it has no watch")
            }
        }
    }

    /// Opens a watch and returns what it says at once.
    pub fn open_watch(&mut self, watch: WatchId, call: &Call, truth: &Truth) -> Vec<Vec<u8>> {
        let (service, watches) = service_of(call);
        assert!(watches, "{} is no watch", call.operation);
        if service == Service::Room {
            self.watches.insert(watch, service);
            let notices = self.watch_room(watch, call, truth);
            return notices.expect("the computer has the room");
        }
        if service == Service::Board {
            let fonsos = params(call, &["agentIds"]).remove("agentIds");
            let fonsos: Vec<String> =
                serde_json::from_value(fonsos.expect("somebody")).expect("a list of texts");
            let [fonso] = &fonsos[..] else {
                panic!("the page of one Fonso needs one board, and not {fonsos:?}");
            };
            self.watches.insert(watch, service);
            let now = board_entry(self.at, fonso, truth);
            self.board_notices += 1;
            let notice = board_notice(&now, self.run, self.board_notices, true);
            self.boards.insert(watch, (fonso.clone(), now));
            return vec![bytes(&notice)];
        }
        let cursor = match service {
            Service::Names => params(call, &["token"]).remove("token"),
            Service::Places => {
                params(call, &[]);
                None
            }
            Service::Approvals => {
                let mut params = params(call, &["cursor", "clientFeatures"]);
                names_the_features(params.remove("clientFeatures"));
                params.remove("cursor")
            }
            Service::Questions => {
                let mut params = params(call, &["cursor", "clientFeatures"]);
                names_what_it_reads_of_questions(params.remove("clientFeatures"));
                params.remove("cursor")
            }
            _ => params(call, &["cursor"]).remove("cursor"),
        };
        self.watches.insert(watch, service);
        let run = format!("{:032x}", self.run);
        let told = &self.told[&service];
        let of_this_run = |its: Option<&Value>, seq: Option<u64>| {
            let is_ours = its.and_then(Value::as_str) == Some(run.as_str());
            seq.filter(|seq| is_ours && *seq >= told.known_since)
        };
        let since = match (service, &cursor) {
            (Service::Fleet, Some(cursor)) => {
                let cursor = cursor.as_str().expect("its cursor is a text");
                let (its, seq) = cursor.split_once(':').expect("it's one of ours");
                of_this_run(Some(&its.into()), seq.parse().ok())
            }
            (Service::Approvals, Some(cursor)) => {
                of_this_run(cursor.get("instance"), cursor["version"].as_u64())
            }
            (Service::Names, Some(token)) => {
                let is_current = *token == self.names_token(told.changes);
                is_current.then_some(told.changes)
            }
            (_, Some(cursor)) => of_this_run(cursor.get("incarnation"), cursor["seq"].as_u64()),
            (_, None) => None,
        };
        let notices = match since {
            Some(since) => self.since(service, since),
            None => self.begin(service),
        };
        notices.iter().map(bytes).collect()
    }

    /// What a watch says that can't go on from anywhere.
    fn begin(&mut self, service: Service) -> Vec<Value> {
        let run = format!("{:032x}", self.run);
        let told = self.told.get_mut(&service).expect("every service is there");
        told.looks += 1;
        let (looks, changes) = (told.looks, told.changes);
        match service {
            Service::Names | Service::Places => vec![json!({"changed": true})],
            Service::Approvals => vec![json!({"type": "reread"})],
            Service::Questions | Service::Rooms => vec![json!({
                "kind": "resync", "asOf": {"incarnation": run, "seq": looks},
                "cursor": {"incarnation": run, "scope": "s", "seq": changes},
            })],
            Service::Fleet => {
                let cursor = format!("{run}:{changes}");
                let rows: Vec<&Value> = told.rows.values().collect();
                let part = |kind: &str, rows: &[&Value], last: bool| json!({"kind": kind, "cursor": cursor, "final": last, "agents": rows});
                if self.splits && rows.len() > 1 {
                    let (first, second) = rows.split_at(rows.len() / 2);
                    return vec![part("resync", first, false), part("changes", second, true)];
                }
                vec![part("resync", &rows, true)]
            }
            Service::Board | Service::Details | Service::Room | Service::Pictures => {
                unreachable!("it has no list")
            }
            Service::OwnProof | Service::SenderKeys | Service::Permissions => {
                unreachable!("it has no watch")
            }
        }
    }

    /// The run of its services as the way on in a list names it.
    pub fn run_name(&self) -> String {
        format!("{}-{}", self.at, self.run)
    }

    fn names_token(&self, changes: u64) -> String {
        format!("names-{}:{changes}", self.at)
    }

    /// The answer to one call that no service refuses.
    pub fn read(&mut self, call: &Call, truth: &Truth) -> Vec<u8> {
        (self.answer(call, truth)).expect("nobody refuses it")
    }

    /// The answer to one call, or the refusal.
    pub fn answer(
        &mut self,
        call: &Call,
        truth: &Truth,
    ) -> Result<Vec<u8>, (Refusal, String, Option<Why>)> {
        let (service, watches) = service_of(call);
        assert!(!watches, "{} is a watch", call.operation);
        let run = format!("{:032x}", self.run);
        if service == Service::OwnProof {
            params(call, &[]);
            let accepted = json!({"result": {"state": "accepted", "reason": null}});
            return Ok(bytes(&accepted));
        }
        if service == Service::Permissions {
            let answer = truth.allowed.answer(self.at, call);
            return answer.map_err(|(code, causes)| {
                (Refusal::NotNow, code.to_owned(), Why::of_value(&causes))
            });
        }
        if service == Service::Board {
            let params = params(call, &["agentId", "ifVersion"]);
            let fonso = params["agentId"].as_str().expect("a Fonso");
            let Some(board) = truth.board(self.at, fonso) else {
                return Err((Refusal::NotNow, "not_found".to_owned(), None));
            };
            let is_held = params.get("ifVersion") == Some(&board["version"]);
            let unchanged = json!({"unchanged": true, "version": board["version"]});
            return Ok(bytes(if is_held { &unchanged } else { &board }));
        }
        if service == Service::Room {
            let answer = self.read_room(call, truth);
            return answer.map_err(|code| (Refusal::NotAllowed, code.to_owned(), None));
        }
        if service == Service::Details {
            return match self.history(call, truth) {
                Said::Body(body) => Ok(body),
                Said::Refused { code, .. } => {
                    let refusal = Refusal::from_word(&code, RefusalDetail::default());
                    Err((refusal, code, None))
                }
            };
        }
        if service == Service::Pictures {
            let ids = params(call, &["agentIds"]).remove("agentIds");
            let ids = serde_json::from_value::<Vec<String>>(ids.expect("somebody"));
            return Ok(bytes(&truth.pictures(&ids.expect("a list of texts"))));
        }
        let names_token = self.names_token(self.told[&service].changes);
        let told = self.told.get_mut(&service).expect("every service is there");
        told.looks += 1;
        let (looks, changes) = (told.looks, told.changes);
        let rows: Vec<&Value> = told.rows.values().collect();
        Ok(bytes(&match service {
            Service::Questions => {
                let mut params = params(call, &["clientFeatures"]);
                names_what_it_reads_of_questions(params.remove("clientFeatures"));
                let stamp = |row: &&Value| {
                    let mut row = (*row).clone();
                    row["asOf"] = json!({"incarnation": run, "seq": looks});
                    row
                };
                Value::Array(rows.iter().map(stamp).collect())
            }
            Service::Rooms => {
                params(call, &[]);
                json!({"rooms": rows})
            }
            Service::Names => {
                let mut answer = json!({
                    "generation": changes, "incarnation": run, "token": names_token,
                    "logPosition": truth.names_changed, "unchanged": true,
                });
                if params(call, &["token"]).get("token") != Some(&names_token.into()) {
                    answer["unchanged"] = false.into();
                    answer["agents"] = json!(rows);
                }
                json!({"result": answer})
            }
            Service::Places => {
                let mut params = params(call, &["agentIds"]);
                let ids = params.remove("agentIds").expect("somebody is asked for");
                let ids: Vec<String> = serde_json::from_value(ids).expect("a list of texts");
                assert!(!ids.is_empty(), "nobody is asked for");
                assert!(ids.len() <= 64, "too many are asked for at once");
                let rows: Vec<&Value> = ids.iter().filter_map(|id| told.rows.get(id)).collect();
                json!({"result": {"agents": rows}})
            }
            Service::Fleet => {
                let token = format!("{run}:{changes}");
                if params(call, &["token"]).get("token") == Some(&token.as_str().into()) {
                    json!({"unchanged": true, "token": token})
                } else {
                    json!({"unchanged": false, "token": token, "agents": rows})
                }
            }
            Service::Approvals => {
                let mut params = params(call, &["if_revision", "continuation", "clientFeatures"]);
                names_the_features(params.remove("clientFeatures"));
                let revision = format!("{run}:{changes}");
                if params.get("if_revision") == Some(&revision.as_str().into()) {
                    return Ok(bytes(&json!({"unchanged": true, "revision": revision})));
                }
                let from = params
                    .get("continuation")
                    .and_then(|page| page["from"].as_u64());
                let from = (from.unwrap_or(0) as usize).min(rows.len());
                let to = (from + CARDS_ON_A_PAGE).min(rows.len());
                let mut page = json!({"records": rows[from..to], "revision": revision});
                for card in page["records"].as_array_mut().expect("a list") {
                    truth.serves(self.at, card);
                }
                if to < rows.len() {
                    page["continuation"] = json!({ "from": to });
                }
                json!({ "result": page })
            }
            Service::OwnProof
            | Service::SenderKeys
            | Service::Board
            | Service::Details
            | Service::Room
            | Service::Pictures
            | Service::Permissions => unreachable!("answered elsewhere"),
        }))
    }
}

/// What a notice says of one board.
fn board_entry(at: At, fonso: &str, truth: &Truth) -> Value {
    match truth.board(at, fonso) {
        Some(board) => json!({"agentId": fonso, "version": board["version"]}),
        None => {
            json!({"agentId": fonso, "error": {"code": "not_found", "message": "No such head."}})
        }
    }
}

fn board_notice(entry: &Value, run: u64, number: u64, full: bool) -> Value {
    let cursor = json!({"incarnation": format!("{run:032x}"), "scope": "s", "seq": number});
    let mut notice = json!({"kind": "changes", "boards": [entry], "cursor": cursor});
    if full {
        notice["full"] = true.into();
    }
    notice
}
