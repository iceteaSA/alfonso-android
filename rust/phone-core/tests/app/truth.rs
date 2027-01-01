//! What is really so in the world of a test: the Fonsos, where they are, what they do, and what waits for the person.
//!
//! Each toy computer tells the phone its part of it. In the end the pages have to show it. All names are invented.

use std::collections::{BTreeMap, BTreeSet};

use phone_core::Millis;
use serde_json::{Value, json};

use crate::allowed::Allowed;
use crate::asked::Asked;
use crate::guards::{Filed, Guards};
use crate::noting::Paper;
use crate::paintings::Painting;
use crate::support::{Random, START};
use crate::talks::Own;

/// So many different boards a Fonso can have.
pub const BOARDS: u64 = 7;

/// The most lanes that one of them has.
pub const LANES: u64 = 5;

/// A computer, by its place in the world.
pub type At = usize;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    Busy,
    Idle(Millis),
    /// It has no session.
    NotRunning,
}

#[derive(Clone, Debug)]
pub struct Fonso {
    pub name: String,
    pub at: At,
    /// How often it has moved.
    pub epoch: i64,
    pub doing: Doing,
    pub last_failed: Option<Millis>,
    pub status: Option<Value>,
    pub released_here: Option<Value>,
    pub words: Option<String>,
    /// Its open questions, each with its revision. They go with it when it moves.
    pub questions: BTreeMap<String, u64>,
    /// What its board says. The same number is the same board with the same version, so a board can change back.
    pub board: u64,
    /// When that last changed, by the computer's clock.
    pub board_changed_at: Millis,
    pub picture: Option<Painting>,
    /// How far its history has come, see `histories`.
    pub steps: u64,
    /// The program that it runs in.
    pub harness: &'static str,
    pub labels: Vec<&'static str>,
    pub workspace: Option<&'static str>,
    /// It's on its way to another computer or program.
    pub is_moving: bool,
    /// It's being moved to this computer. Until it's there, the old one lets nobody change anything of it.
    pub goes_to: Option<At>,
}

/// A question that a worker of a Fonso has asked. It stays on its computer when the Fonso moves.
#[derive(Clone, Debug)]
pub struct OfAWorker {
    pub fonso: String,
    pub at: At,
    pub revision: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub fonso: String,
    pub ends_at: Option<Millis>,
    /// Android has to check the person before a yes.
    pub needs_check: bool,
    /// What it asks for, if its yes is a signature.
    pub signed: Option<Filed>,
    /// The text that has to be read before a yes.
    pub text: Option<String>,
    /// It's of a kind that has a page of its own.
    pub is_elsewhere: bool,
}

/// A post that somebody has written.
#[derive(Clone, Debug)]
pub struct Written {
    /// The Fonso, if it's one.
    pub by: Option<String>,
    /// The computer that the post names.
    pub on: Option<At>,
    pub words: String,
}

/// Everything that is so.
#[derive(Clone, Debug, Default)]
pub struct Truth {
    pub service_words: BTreeMap<At, phone_wire::services::ServiceWords>,
    pub fonsos: BTreeMap<String, Fonso>,
    /// The open questions of workers.
    pub of_workers: BTreeMap<String, OfAWorker>,
    /// A move isn't over at once.
    pub moves_take_time: bool,
    /// The approvals of each computer.
    pub cards: BTreeMap<(At, String), Card>,
    /// The rooms of each computer, with the number of their last event.
    pub rooms: BTreeMap<(At, String), u64>,
    /// What the person has said in the rooms, by room and number. Everything else there follows from the number.
    pub said: BTreeMap<(String, u64), Own>,
    /// Posts with words of their own, by room and number.
    pub written: BTreeMap<(String, u64), Written>,
    /// How far they have read each room. The computers share that.
    pub read: BTreeMap<String, u64>,
    /// How often the names have changed. The computers share them.
    pub names_changed: i64,
    /// Everybody who comes has a picture, and now and then somebody gets another one.
    pub paints: bool,
    /// What becomes of the questions and approvals, and everything else that a computer was told to do.
    pub asked: Asked,
    /// What checks the signatures.
    pub guards: Guards,
    /// Those that never go away, because the person writes to them.
    pub stays: BTreeSet<String>,
    /// What may be done without asking.
    pub allowed: Allowed,
    /// The project of a Fonso, as its row names it. The others say none.
    pub projects: BTreeMap<String, Value>,
    /// Each Fonso has a document, and people write notes on it.
    pub notes: bool,
    pub papers: BTreeMap<String, Paper>,
    last: u64,
}

pub fn key_of(at: At) -> String {
    // The store takes only what can be a key.
    format!("{:064x}", at + 0x1000)
}

pub fn box_of(at: At) -> String {
    format!("{at:032x}")
}

pub fn name_of(at: At) -> String {
    format!("computer {at}")
}

impl Truth {
    pub fn number(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    pub fn hire(&mut self, at: At) -> String {
        let number = self.number();
        let id = format!("agent_{number:04}");
        let fonso = Fonso {
            last_failed: None,
            status: None,
            released_here: None,
            name: format!("Name {number}"),
            at,
            epoch: 1,
            // Longer than a day ago, so that it doesn't get sleepy in the middle of a test.
            doing: Doing::Idle(START - 3 * 24 * 3_600_000),
            words: None,
            questions: BTreeMap::new(),
            board: number % BOARDS,
            board_changed_at: START - 3_600_000,
            picture: self.paints.then_some(Painting(number)),
            steps: number % 4,
            harness: "opencode",
            labels: Vec::new(),
            workspace: None,
            is_moving: false,
            goes_to: None,
        };
        self.fonsos.insert(id.clone(), fonso);
        self.names_changed += 1;
        if self.notes {
            self.papers.insert(id.clone(), Paper::new(&id));
        }
        id
    }

    pub fn ask(&mut self, fonso: &str) -> String {
        let id = format!("ask_{:04}", self.number());
        let fonso = self.fonsos.get_mut(fonso).expect("it's there");
        fonso.questions.insert(id.clone(), 1);
        if self.notes && !self.last.is_multiple_of(3) {
            self.wants_a_verdict(&id);
        }
        id
    }

    /// The same by a worker of this Fonso.
    pub fn a_worker_asks(&mut self, fonso: &str) -> String {
        let id = format!("askw_{:04}", self.number());
        let of = OfAWorker {
            fonso: fonso.to_owned(),
            at: self.fonsos[fonso].at,
            revision: 1,
        };
        self.of_workers.insert(id.clone(), of);
        id
    }

    /// The Fonso runs on this computer now. Everything of it has gone along, also what was recorded about its questions.
    pub fn arrives(&mut self, id: &str, at: At) {
        let fonso = self.fonsos.get_mut(id).expect("it's there");
        let from = std::mem::replace(&mut fonso.at, at);
        fonso.goes_to = None;
        if from == at {
            return;
        }
        fonso.epoch += 1;
        for (question, ended) in &mut self.asked.ended {
            if ended.fonso == id && ended.at == from && !question.starts_with("askw") {
                ended.at = at;
            }
        }
    }

    /// The next thing that happens to a Fonso that moves: it's held back for that, it arrives, or it stays after all.
    pub fn moves_on(&mut self, id: &str, to: At, stays: bool) {
        let fonso = self.fonsos.get_mut(id).expect("it's there");
        match fonso.goes_to {
            None if fonso.at != to => fonso.goes_to = Some(to),
            None => {}
            Some(_) if stays => fonso.goes_to = None,
            Some(to) => self.arrives(id, to),
        }
    }

    /// Every move comes to its end.
    pub fn moves_are_over(&mut self) {
        let moves = |(id, fonso): (&String, &Fonso)| Some((id.clone(), fonso.goes_to?));
        let moving: Vec<_> = self.fonsos.iter().filter_map(moves).collect();
        for (id, to) in moving {
            self.arrives(&id, to);
        }
    }

    /// All questions that wait: the id, the Fonso that it counts for, the computer that has it, and the revision.
    pub fn open_questions(&self) -> impl Iterator<Item = (&String, &String, At, u64)> {
        let of_fonsos = self.fonsos.iter().flat_map(|(fonso, its)| {
            (its.questions.iter()).map(move |(id, revision)| (id, fonso, its.at, *revision))
        });
        let of_workers = self.of_workers.iter();
        of_fonsos.chain(of_workers.map(|(id, its)| (id, &its.fonso, its.at, its.revision)))
    }

    pub fn file_card(&mut self, at: At, fonso: &str, ends_at: Option<Millis>) -> String {
        let id = format!("el_{:04}", self.number());
        let card = Card {
            fonso: fonso.to_owned(),
            ends_at,
            needs_check: false,
            signed: None,
            text: None,
            is_elsewhere: false,
        };
        self.cards.insert((at, id.clone()), card);
        id
    }

    fn any_fonso(&self, random: &mut Random) -> Option<String> {
        let ids: Vec<&String> = self.fonsos.keys().collect();
        (!ids.is_empty()).then(|| ids[random.below(ids.len())].clone())
    }

    /// Something changes. `computers` counts one more than there are: some Fonsos are where the phone isn't paired.
    pub fn change(&mut self, random: &mut Random, computers: usize, real: Millis) {
        let at = random.below(computers);
        let Some(id) = self.any_fonso(random) else {
            self.hire(at);
            return;
        };
        let number = self.number();
        let are_many = self.fonsos.len() > 2;
        let its_place = self.fonsos[&id].at;
        let what = random.below(if self.paints { 24 } else { 21 });
        let fonso = self.fonsos.get_mut(&id).expect("it's there");
        match what {
            21.. => {
                // Only a few different ones, so that two Fonsos can have the same, and one can get its old one back.
                let picture = Painting(random.below(20) as u64);
                fonso.picture = (!random.once_in(8)).then_some(picture);
                self.names_changed += 1;
            }
            19..21 => {
                let questions: Vec<&String> = fonso.questions.keys().collect();
                if !questions.is_empty() {
                    let id = questions[random.below(questions.len())].clone();
                    if self.asked.kept.remove(&id).is_none() {
                        self.asked.kept.insert(id, real);
                    }
                }
            }
            16..19 => {
                let board = random.below(BOARDS as usize) as u64;
                fonso.set_board(board, real);
            }
            0 => {
                self.hire(at);
            }
            1 if are_many && !self.stays.contains(&id) => {
                self.fonsos.remove(&id);
                self.cards.retain(|_, card| card.fonso != id);
                self.names_changed += 1;
            }
            1 | 2 => {
                fonso.name = format!("Name {number}");
                self.names_changed += 1;
            }
            3 | 4 if self.moves_take_time => {
                let stays = random.once_in(3);
                self.moves_on(&id, at, stays);
            }
            3 | 4 => self.arrives(&id, at),
            5..8 => {
                fonso.doing = match random.below(4) {
                    0 | 1 => Doing::Busy,
                    2 => Doing::Idle(real - random.between(0, 10_000_000)),
                    _ => Doing::NotRunning,
                };
            }
            8 | 9 => {
                fonso.words = (!random.once_in(4)).then(|| format!("Words {number}"));
            }
            10 | 11 => {
                self.ask(&id);
            }
            // Nobody else can change anything of it either.
            12 if fonso.goes_to.is_some() => {}
            12 => {
                if let Some(mut question) = fonso.questions.first_entry() {
                    if random.once_in(2) {
                        *question.get_mut() += 1;
                    } else {
                        let (question, revision) = question.remove_entry();
                        let how = random.below(3);
                        self.asked
                            .ends_elsewhere(question, revision, &id, its_place, how, number);
                    }
                }
            }
            13 => {
                let ends_at = random.once_in(2).then(|| real + 3_600_000);
                let card = self.file_card(at, &id, ends_at);
                let needs_check = random.once_in(2);
                let card = self.cards.get_mut(&(at, card)).expect("it was just filed");
                card.needs_check = needs_check;
            }
            14 => {
                if let Some((key, card)) = self.cards.pop_first() {
                    self.asked.card_ends_elsewhere(key, card, random.below(3));
                }
            }
            _ => {
                let room = format!("rm_{}", random.below(4));
                let head = self.rooms.entry((at, room)).or_default();
                *head += 1;
            }
        }
        if random.once_in(3)
            && let Some(fonso) = self.fonsos.get_mut(&id)
        {
            fonso.steps += 1 + random.below(4) as u64;
        }
    }

    // What a computer tells, row by row

    pub fn names(&self) -> BTreeMap<String, Value> {
        let row = |(id, fonso): (&String, &Fonso)| {
            let mut row = json!({
                "agentId": id, "displayName": fonso.name, "tag": "", "labels": fonso.labels, "role": "head",
            });
            if let Some(picture) = fonso.picture {
                row["avatar"] = picture.named();
            }
            (id.clone(), row)
        };
        self.fonsos.iter().map(row).collect()
    }

    /// The answer to `agent.avatar_read`, bare. Whoever isn't known or has no picture isn't in it.
    pub fn pictures(&self, ids: &[String]) -> Value {
        let row = |id: &String| Some(self.fonsos.get(id)?.picture?.row(id));
        let rows: Vec<Value> = ids.iter().filter_map(row).collect();
        json!({"avatars": rows})
    }

    pub fn places(&self, at: At) -> BTreeMap<String, Value> {
        let row = |(id, fonso): (&String, &Fonso)| {
            let is_here = fonso.at == at;
            let mut row = json!({
                "agent_id": id, "known": true, "stale": false, "epoch": fonso.epoch,
                "cut_id": fonso.is_moving.then_some("cut-1"),
                "status": if is_here { "held_here" } else { "held_elsewhere" },
                "holder": box_of(fonso.at), "holder_box": box_of(fonso.at),
                "holder_name": name_of(fonso.at), "read_at_ms": 700,
            });
            if let Some(to) = fonso.goes_to.filter(|_| is_here) {
                row["moving"] = json!({
                    "cut_id": "cut-1", "side": "source", "step": "published",
                    "peer": box_of(to), "peer_name": name_of(to),
                });
            }
            (id.clone(), row)
        };
        self.fonsos.iter().map(row).collect()
    }

    pub fn fleet(&self, at: At) -> BTreeMap<String, Value> {
        let here = self.fonsos.iter().filter(|(_, fonso)| fonso.at == at);
        here.map(|(id, fonso)| {
            let (activity, since) = match fonso.doing {
                Doing::Busy => ("busy", None),
                Doing::Idle(since) => ("idle", Some(since)),
                Doing::NotRunning => ("unknown", None),
            };
            let session = json!({
                "harness": fonso.harness, "session": format!("ses-{id}"), "state": "active",
            });
            let mut row = json!({
                "agentId": id, "activity": activity, "activityAtMs": since,
                "residence": if fonso.doing == Doing::NotRunning { Value::Null } else { session },
                "board": {
                    "statusText": fonso.words, "lanes": [], "truncated": false,
                    "updatedAtMs": fonso.board_changed_at,
                },
                "work": fonso.running_work(),
                // In a list update, null clears a previous status. Omitting it means no change.
                "status": fonso.status,
                "releasedHere": fonso.released_here,
                "last_turn_failed": fonso.last_failed.map(|at| json!({"at_ms": at, "in_a_row": 1})),
            });
            if let Some(project) = self.projects.get(id) {
                row["project"] = project.clone();
            }
            if let Some(workspace) = fonso.workspace {
                row["workspace"] = json!({"id": workspace, "name": "Garden"});
            }
            if let Some(layers) = self.asked.quiet(at, id) {
                row["dnd_layers"] = layers;
            }
            (id.clone(), row)
        })
        .collect()
    }

    /// The answer to `board.state`. `None` if no Fonso with this id is on this computer.
    pub fn board(&self, at: At, id: &str) -> Option<Value> {
        let fonso = self.fonsos.get(id).filter(|fonso| fonso.at == at)?;
        Some(board(id, fonso.board))
    }

    pub fn questions(&self, at: At) -> BTreeMap<String, Value> {
        let here = self.open_questions().filter(|(_, _, its, _)| *its == at);
        here.map(|(id, fonso, _, revision)| (id.clone(), self.asked.record(id, revision, fonso)))
            .collect()
    }

    pub fn cards(&self, at: At) -> BTreeMap<String, Value> {
        let here = self.cards.iter().filter(|((its, _), _)| *its == at);
        here.map(|((_, id), card)| (id.clone(), card.json(id)))
            .collect()
    }

    pub fn rooms(&self, at: At) -> BTreeMap<String, Value> {
        let here = self.rooms.iter().filter(|((its, _), _)| *its == at);
        here.map(|((_, id), head)| (id.clone(), self.room_row(at, id, *head)))
            .collect()
    }
}

impl Fonso {
    pub fn set_board(&mut self, board: u64, real: Millis) {
        if self.board != board {
            self.board = board;
            self.board_changed_at = real;
        }
    }
}

/// The question for which one lane of this board waits, if anybody has asked it.
pub fn question_of(board: u64) -> String {
    format!("ask_{:04}", board * 2 + 1)
}

/// The board with this number. Number 0 has no lanes. Each lane says in its title which board it's on. One waits for
/// another Fonso, for which only the phone has a name, one becomes overdue, one waits for the person, and one has time for a
/// while.
fn board(id: &str, number: u64) -> Value {
    let item = |name: &str, state: &str, more: Value| {
        let mut item = json!({"id": name, "text": format!("about {name}"), "state": state});
        let members = item.as_object_mut().expect("an object");
        members.extend(more.as_object().expect("an object").clone());
        item
    };
    let other = format!("agent_{:04}", number * 2);
    let of_other = format!("item:{other}/it_1");
    let waits = |more: Value| {
        let mut wait =
            json!({"on": other, "ref": of_other, "ref_state": "pending", "since_ms": START});
        let members = wait.as_object_mut().expect("an object");
        members.extend(more.as_object().expect("an object").clone());
        wait
    };
    let day = 24 * 3_600_000;
    let items = [
        vec![
            item("it_a", "done", json!({})),
            item("it_b", "active", json!({"changed_at_ms": START})),
        ],
        vec![item("it_c", "blocked", json!({"wait": waits(json!({}))}))],
        vec![item(
            "it_d",
            "active",
            json!({"eta_ms": START + number as i64 * 3_600_000}),
        )],
        vec![item(
            "it_f",
            "blocked",
            json!({"wait": waits(json!({"on": "user", "ref": format!("ask:{}", question_of(number))}))}),
        )],
        vec![item(
            "it_e",
            "blocked",
            json!({"wait": waits(json!({})), "eta_ms": START + 2 * day, "eta_source": "wait"}),
        )],
    ];
    let lanes = items.into_iter().take(number as usize).enumerate();
    let lanes: Vec<Value> = lanes
        .map(|(place, items)| {
            json!({
                "id": format!("ln_{place}"), "title": format!("board {number}, lane {place}"),
                "status": "Going on", "updated_at_ms": START + place as i64, "items": items,
            })
        })
        .collect();
    json!({
        "agentId": id, "version": format!("bv2-{id}-{number}"), "laneBlocks": lanes, "blocks": [],
    })
}

impl Card {
    /// The card while it waits.
    pub fn json(&self, id: &str) -> Value {
        if let Some(filed) = &self.signed {
            let mut card = filed.json(id, &self.fonso);
            if let Some(ends_at) = self.ends_at {
                card["expiresAtMs"] = ends_at.into();
            }
            return card;
        }
        let mut card = json!({
            "elicitationId": id, "state": "pending", "title": format!("Allow {id}"),
            "prompt": format!("May I do {id}?"),
            "kind": "consent", "createdAtMs": START - 100_000 + moment_of(id),
            "requesterLabel": "reserved:example", "requesterName": "Garden Helper",
            "subject": {"agentId": self.fonso, "headAgentId": self.fonso},
            "options": [
                {"id": "allow", "label": "Allow once", "effect": "grant"},
                {"id": "deny", "label": "Not now", "effect": "decline"},
            ],
        });
        // A null would be something that nobody can read, and then the card can only be declined.
        if let Some(ends_at) = self.ends_at {
            card["expiresAtMs"] = ends_at.into();
        }
        if self.is_elsewhere {
            card["kind"] = "vault_recovery_passkey".into();
        }
        if self.needs_check {
            card["requirePresence"] = true.into();
        }
        if let Some(text) = &self.text {
            card["transientPreview"] = json!({"label": "Letter", "bytes": text.len()});
        }
        card
    }
}

/// A moment for each id, each a different one, in the order in which the ids were made.
pub fn moment_of(id: &str) -> Millis {
    let number = id.rsplit('_').next().and_then(|number| number.parse().ok());
    number.unwrap_or(0)
}
