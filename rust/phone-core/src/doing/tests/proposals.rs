//! The names on the page of a proposal: when they come, whom they are asked of, and that nobody says yes before.

use std::collections::BTreeSet;

use phone_hiring::{CannotHire, Proposed, ToHire, ToRetire};
use phone_question::{Event, State};
use phone_views::{ChatOf, Face, KnownFonso};
use phone_wire::{Conditional, FleetList, FleetRow, read_fleet_status};

use super::*;
use crate::doing::SeenNames;
use crate::driver::{NotRun, UnknownCause};

const SAMPLES: &str = include_str!("../../../../phone-hiring/fixtures/hire-app-v1/samples.json");

const PLACES: &str = "enumerate";
const MODELS: &str = "display.model_names";
const DETAILS: &str = "agent.details";

/// A recorded proposal: the first one hires into the project of Juniper, and the second one retires a Fonso.
fn recorded_one(place: usize) -> Value {
    let samples: Value = serde_json::from_str(SAMPLES).expect("it's JSON");
    let mut record = samples["ask-list-open-proposals"]["reply"]["result"][place].clone();
    record["requestID"] = "ask-1".into();
    record["revision"] = 1.into();
    record
}

fn fleet_row(row: &Value) -> Arc<FleetRow> {
    let body = json!({ "unchanged": false, "token": "t", "agents": [row] }).to_string();
    let Ok(Conditional::Full(fleet)) = read_fleet_status(body.as_bytes()) else {
        panic!("{body}");
    };
    let fleet = FleetList::from(fleet);
    let mut rows = fleet.rows().values();
    rows.next().expect("one row").clone()
}

fn known(id: &str, name: &str, project: &Value, head: Option<&str>) -> KnownFonso {
    let row = json!({
        "agentId": id, "activity": "idle", "project": project, "supervisorAgentId": head,
    });
    KnownFonso {
        fonso: id.into(),
        name: Some(name.into()),
        project: None,
        project_id: None,
        leads: head.is_none(),
        row: Some(fleet_row(&row)),
        face: Face::default(),
        on: Some(STUDIO.into()),
        chat: ChatOf::Unknown,
    }
}

/// Juniper leads the project, and Harbour-signs works under it. The rows don't say what the project is called.
fn fonsos(head: &str, project: Option<&str>) -> SeenNames {
    let project = json!({ "id": "project-reef", "name": project });
    let signs = known(
        "agent_00000004",
        "Harbour-signs",
        &project,
        Some("agent_00000002"),
    );
    SeenNames {
        fonsos: vec![known("agent_00000002", head, &project, None), signs],
        are_read: true,
        face: Face {
            file: Some("the face of Harbour-signs".into()),
            ..Face::default()
        },
    }
}

fn places() -> Value {
    json!({ "workspaces": [], "projects": [{ "project_id": "project-reef", "name": "Harbour walk" }] })
}

fn models() -> Value {
    json!({ "models": { "anthropic/claude-opus-4-7": { "name": "Opus 4.7" } } })
}

fn details() -> Value {
    json!({ "purpose": "The signs along the harbour." })
}

fn answer_to(operation: &str) -> Value {
    match operation {
        PLACES => places(),
        MODELS => models(),
        DETAILS => details(),
        other => panic!("nobody has asked for {other}"),
    }
}

/// What the page needs beside the question itself.
fn asks_for_a_name(operation: &str) -> bool {
    [PLACES, MODELS, DETAILS].contains(&operation)
}

impl Bench {
    /// The recorded proposal is listed, and its page is open. The reading of the question has ended.
    fn opens_the_proposal(record: &Value, names: Option<SeenNames>) -> (Self, PageNumber) {
        let mut bench = Self::new();
        bench.lists("ask-1", Some(record));
        bench.seen.names = names;
        bench.sees();
        let number = bench.opens("ask-1");
        bench.ends("ask.get", Some(record));
        (bench, number)
    }

    /// The oldest look for this ends, with an answer or without one.
    fn ends(&mut self, operation: &str, body: Option<&Value>) {
        let place = self.looks.iter().position(|(_, its)| its == operation);
        let look = self.looks.remove(place.expect(operation)).0;
        let body = body.map(|body| json!({ "result": body }).to_string());
        let answer = body.map(|body| Answer::Body(body.into_bytes()));
        self.does(|doing, now| doing.looked(look, answer, None, now));
    }

    fn refuses(&mut self, operation: &str) {
        let place = self.looks.iter().position(|(_, its)| its == operation);
        let look = self.looks.remove(place.expect(operation)).0;
        let answer = Answer::Refused {
            code: "unknown_method".into(),
            message: None,
            detail: None,
        };
        self.does(|doing, now| doing.looked(look, Some(answer), None, now));
    }

    /// The names that are being asked for.
    fn asks(&self) -> Vec<&str> {
        let looks = self.looks.iter().map(|(_, operation)| &**operation);
        looks
            .filter(|operation| asks_for_a_name(operation))
            .collect()
    }

    fn proposed(&self) -> Proposed {
        self.page().proposal.expect("a proposal").proposed.clone()
    }

    fn to_hire(&self) -> ToHire {
        match self.proposed() {
            Proposed::Hire(hire) => *hire,
            Proposed::Retire(_) => panic!("it hires"),
        }
    }

    fn to_retire(&self) -> ToRetire {
        match self.proposed() {
            Proposed::Retire(retire) => retire,
            Proposed::Hire(_) => panic!("it retires"),
        }
    }

    /// The finger comes down on the page with this number.
    fn says_yes_to(&mut self, page: u64) {
        self.does(|doing, now| doing.on_question(Event::Approve { page }, now));
    }

    fn says_yes(&mut self) {
        self.says_yes_to(self.page().number);
    }

    fn proposal_calls(&self) -> usize {
        self.doing.wants().names.iter().len()
    }
}

const READING: Result<(), CannotHire> = Err(CannotHire::StillReading);

#[test]
fn a_hire_is_offered_once_everything_on_it_has_its_name() {
    // What the lists know is there with the first page.
    let seen = fonsos("Juniper", None);
    let (mut bench, _) = Bench::opens_the_proposal(&recorded_one(0), Some(seen));
    let hire = bench.to_hire();
    assert_eq!(
        hire.reports_to.and_then(|it| it.name),
        Some("Juniper".into())
    );
    assert_eq!(hire.can_hire, READING);
    assert_eq!(bench.asks(), [PLACES, MODELS]);
    bench.says_yes();
    assert!(bench.changes.is_empty());

    bench.ends(PLACES, Some(&places()));
    assert_eq!(
        bench.to_hire().can_hire,
        READING,
        "the model has only its id"
    );
    bench.ends(MODELS, Some(&models()));
    let hire = bench.to_hire();
    assert_eq!(hire.can_hire, Ok(()));
    assert_eq!(
        hire.place.and_then(|it| it.name),
        Some("Harbour walk".into())
    );
    assert_eq!(hire.model.and_then(|it| it.name), Some("Opus 4.7".into()));
    // Nobody is asked for what is there.
    bench.sees();
    bench.waits(60 * SECOND);
    assert_eq!(bench.asks(), [""; 0]);

    bench.says_yes();
    bench.says_yes();
    let [(_, operation, params)] = &bench.changes[..] else {
        panic!("{:?}", bench.changes);
    };
    assert_eq!(operation, "ask.persist_answer");
    assert_eq!(
        (&params["answer"], &params["expectedRevision"]),
        (&json!("Approve"), &json!(1))
    );
}

#[test]
fn a_retirement_shows_who_it_is_and_waits_for_the_purpose() {
    let seen = fonsos("Juniper", Some("Harbour walk"));
    let (bench, _) = Bench::opens_the_proposal(&recorded_one(1), Some(seen.clone()));
    let shown = bench.to_retire();
    // The proposal calls it by another name.
    assert_eq!(&*shown.name, "Harbour-signs");
    assert_eq!(shown.fonso.expect("it's known").face, seen.face);
    assert_eq!(shown.at_work.place.as_deref(), Some("Harbour walk"));
    assert_eq!(shown.at_work.reports_to.as_deref(), Some("Juniper"));
    assert_eq!(shown.at_work.is_busy, Some(false));
    assert!(shown.is_reading && !shown.can_retire);
    assert_eq!(bench.asks(), [DETAILS]);

    let mut without = bench;
    without.refuses(DETAILS);
    let shown = without.to_retire();
    assert!(shown.can_retire && !shown.is_reading);
    assert_eq!(shown.at_work.purpose, None);

    let (mut bench, _) = Bench::opens_the_proposal(&recorded_one(1), Some(seen));
    bench.ends(DETAILS, Some(&details()));
    let shown = bench.to_retire();
    assert!(shown.can_retire);
    assert_eq!(
        shown.at_work.purpose,
        Some("The signs along the harbour.".into())
    );
    bench.says_yes();
    assert_eq!(bench.changes.len(), 1);
}

/// After a start by an alert, the lists come behind the question.
#[test]
fn the_lists_come_late() {
    let nobody = SeenNames {
        fonsos: Vec::new(),
        are_read: false,
        face: Face::default(),
    };
    let (mut bench, _) = Bench::opens_the_proposal(&recorded_one(0), Some(nobody.clone()));
    bench.ends(PLACES, Some(&places()));
    bench.ends(MODELS, Some(&models()));
    assert_eq!(bench.to_hire().can_hire, READING, "its head can still come");
    bench.seen.names = Some(fonsos("Juniper", None));
    bench.sees();
    assert_eq!(bench.to_hire().can_hire, Ok(()));
    // The computer has said who is there, and the head isn't among them.
    let nobody = SeenNames {
        are_read: true,
        ..nobody
    };
    bench.seen.names = Some(nobody);
    bench.sees();
    assert_eq!(bench.to_hire().can_hire, Err(CannotHire::NotAllShown));
}

#[test]
fn a_computer_that_refuses_or_is_silent_is_asked_again_only_for_a_reason() {
    for is_refused in [true, false] {
        let seen = fonsos("Juniper", None);
        let (mut bench, number) = Bench::opens_the_proposal(&recorded_one(0), Some(seen));
        let fails = |bench: &mut Bench| {
            for operation in [PLACES, MODELS] {
                match is_refused {
                    true => bench.refuses(operation),
                    false => bench.ends(operation, None),
                }
            }
        };
        fails(&mut bench);
        // The ids are there, and that of a place tells nobody anything.
        let hire = bench.to_hire();
        assert_eq!(hire.can_hire, Err(CannotHire::NotAllShown));
        assert_eq!(&*hire.place.expect("one").id, "project-reef");
        bench.says_yes();
        assert!(bench.changes.is_empty());
        bench.sees();
        bench.waits(600 * SECOND);
        assert_eq!(bench.asks(), [""; 0]);

        bench.on_question(number, OnQuestion::TryNow);
        assert_eq!(bench.asks(), [PLACES, MODELS]);
        assert_eq!(bench.to_hire().can_hire, READING);
        fails(&mut bench);
        bench.does(|doing, now| drop(doing.back(now)));
        assert_eq!(bench.asks(), [""; 0]);
        bench.does(Doing::front);
        assert_eq!(bench.asks(), [PLACES, MODELS]);
        fails(&mut bench);
        bench.hear(Fact::SessionDown(1));
        assert_eq!(bench.asks(), [""; 0]);
        bench.hear(Fact::SessionUp(1));
        assert_eq!(bench.asks(), [PLACES, MODELS]);
        // The model has no name, but its id says exactly what it is.
        bench.ends(PLACES, Some(&places()));
        bench.refuses(MODELS);
        let hire = bench.to_hire();
        assert_eq!(hire.can_hire, Ok(()));
        let model = hire.model.expect("one");
        assert_eq!(
            (&*model.id, model.name),
            ("anthropic/claude-opus-4-7", None)
        );
    }
}

#[test]
fn a_session_that_ends_in_the_middle_takes_its_questions_along() {
    let seen = fonsos("Juniper", None);
    let (mut bench, _) = Bench::opens_the_proposal(&recorded_one(0), Some(seen));
    let old: Vec<_> = bench.looks.iter().map(|(look, _)| *look).collect();
    bench.hear(Fact::SessionDown(1));
    bench.said();
    bench.hear(Fact::SessionUp(1));
    let said = bench.said();
    let forgets = said.iter().filter(|word| *word == "forget the look");
    assert_eq!(forgets.count(), 2, "{said:?}");
    // Their ends cross the new questions.
    for look in old {
        bench.looks.retain(|(its, _)| *its != look);
        bench.does(|doing, now| doing.looked(look, None, None, now));
    }
    assert_eq!(bench.to_hire().can_hire, READING);
    bench.ends(PLACES, Some(&places()));
    bench.ends(MODELS, Some(&models()));
    assert_eq!(bench.to_hire().can_hire, Ok(()));
}

#[test]
fn a_name_that_changes_under_the_finger_takes_the_yes_away() {
    let seen = fonsos("Juniper", Some("Harbour walk"));
    let (mut bench, _) = Bench::opens_the_proposal(&recorded_one(0), Some(seen));
    bench.ends(MODELS, Some(&models()));
    let page = bench.page().number;
    for (head, project) in [("Tally", "Harbour walk"), ("Juniper", "Another harbour")] {
        bench.seen.names = Some(fonsos(head, Some(project)));
        bench.sees();
        assert_eq!(bench.to_hire().can_hire, Ok(()));
        bench.says_yes_to(page);
        assert!(bench.changes.is_empty(), "{head} in {project}");
    }
    bench.says_yes();
    assert_eq!(bench.changes.len(), 1);

    // A mood isn't what the person agrees to.
    let seen = fonsos("Juniper", Some("Harbour walk"));
    let (mut bench, _) = Bench::opens_the_proposal(&recorded_one(1), Some(seen.clone()));
    bench.ends(DETAILS, Some(&details()));
    let page = bench.page().number;
    bench.seen.names = Some(SeenNames {
        face: Face::default(),
        ..seen
    });
    bench.sees();
    assert!(bench.page().number > page);
    bench.says_yes_to(page);
    assert_eq!(bench.changes.len(), 1);
}

#[test]
fn a_page_that_is_closed_waits_for_nothing() {
    let seen = fonsos("Juniper", None);
    let (mut bench, _) = Bench::opens_the_proposal(&recorded_one(0), Some(seen));
    let looks = std::mem::take(&mut bench.looks);
    bench.said();
    bench.does(Doing::closes);
    let said = bench.said();
    let forgets = said.iter().filter(|word| *word == "forget the look");
    assert_eq!(forgets.count(), 2, "{said:?}");
    assert_eq!(bench.proposal_calls(), 0);
    for (look, operation) in looks {
        let body = json!({ "result": answer_to(&operation) }).to_string();
        let answer = Answer::Body(body.into_bytes());
        bench.does(|doing, now| doing.looked(look, Some(answer), None, now));
    }
    // The next opening asks once more.
    bench.opens("ask-1");
    assert_eq!(bench.asks(), [PLACES, MODELS]);

    // Another question needs no names at all.
    bench.lists("ask-2", Some(&question("ask-2", 1)));
    bench.looks.clear();
    bench.opens("ask-2");
    assert_eq!((bench.asks(), bench.proposal_calls()), (vec![], 0));
}

#[test]
fn only_what_stands_on_the_page_makes_another_one() {
    let mut seen = fonsos("Juniper", Some("Harbour walk"));
    let (mut bench, _) = Bench::opens_the_proposal(&recorded_one(0), Some(seen.clone()));
    bench.ends(MODELS, Some(&models()));
    let page = bench.page();
    seen.fonsos[1].name = Some("Somebody else".into());
    seen.fonsos[0].face.file = Some("asleep".into());
    seen.fonsos.push(known(
        "agent_00000009",
        "Wren",
        &json!({ "id": "another", "name": "Tides" }),
        None,
    ));
    bench.seen.names = Some(seen);
    bench.sees();
    assert_eq!(bench.page(), page);
}

/// The random numbers of a test.
struct Random(u64);

impl Random {
    fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }
}

/// A phone, its computer, and somebody who presses "Hire" or "Retire" as soon as it's there.
struct World {
    random: Random,
    bench: Bench,
    number: Option<PageNumber>,
    /// The question as the computer has it.
    truth: Value,
    has_a_session: bool,
    is_back: bool,
    /// The pages that the person has had in front of them lately.
    looked_at: Vec<phone_question::Page>,
    recorded: usize,
}

fn is_named(page: &phone_question::Page) -> bool {
    let proposal = page.proposal.as_ref().expect("a proposal");
    match &proposal.proposed {
        Proposed::Hire(hire) => [&hire.place, &hire.reports_to]
            .into_iter()
            .all(|it| it.as_ref().is_some_and(|it| it.name.is_some())),
        Proposed::Retire(retire) => retire.fonso.as_ref().is_some_and(|it| it.name.is_some()),
    }
}

fn is_offered(page: &phone_question::Page) -> bool {
    let proposal = page.proposal.as_ref().expect("a proposal");
    match &proposal.proposed {
        Proposed::Hire(hire) => hire.can_hire.is_ok(),
        Proposed::Retire(retire) => retire.can_retire,
    }
}

impl World {
    fn new(case: u64) -> Self {
        let mut random = Random(case.wrapping_mul(0xD6E8_FEB8_6659_FD93));
        let truth = recorded_one(random.below(2));
        let mut bench = Bench::new();
        bench.lists("ask-1", Some(&truth));
        bench.seen.names = Some(SeenNames {
            fonsos: Vec::new(),
            are_read: false,
            face: Face::default(),
        });
        bench.sees();
        Self {
            random,
            bench,
            number: None,
            truth,
            has_a_session: true,
            is_back: false,
            looked_at: Vec::new(),
            recorded: 0,
        }
    }

    /// What is true after everything.
    fn looks(&mut self) {
        if self.number.is_none() || self.bench.doing.questions.page().is_none() {
            return;
        }
        let page = self.bench.page();
        if page.proposal.is_none() {
            return;
        }
        assert!(!is_offered(&page) || is_named(&page), "{page:?}");
        self.looked_at.push(page);
        if self.looked_at.len() > 4 {
            self.looked_at.remove(0);
        }
    }

    /// The oldest or any other look ends.
    fn a_look_ends(&mut self, is_kind: bool) {
        if self.bench.looks.is_empty() {
            return;
        }
        let place = self.random.below(self.bench.looks.len());
        let (look, operation) = self.bench.looks.remove(place);
        let body = match &*operation {
            "ask.get" => self.truth.clone(),
            operation => answer_to(operation),
        };
        let answer = match self.random.below(if is_kind { 1 } else { 5 }) {
            3 => None,
            4 if operation != "ask.get" => Some(Answer::Refused {
                code: "unknown_method".into(),
                message: None,
                detail: None,
            }),
            _ => Some(Answer::Body(
                json!({ "result": body }).to_string().into_bytes(),
            )),
        };
        let answer = answer.filter(|_| self.has_a_session);
        (self.bench).does(|doing, now| doing.looked(look, answer, None, now));
    }

    fn a_change_ends(&mut self, is_kind: bool) {
        let Some((_, operation, params)) = self.bench.changes.last() else {
            return;
        };
        assert_eq!(operation, "ask.persist_answer");
        assert_eq!(params["answer"], "Approve");
        let is_new = self.truth.get("answeredAt").is_none();
        let is_current = params["expectedRevision"] == self.truth["revision"];
        let way = self.random.below(if is_kind { 1 } else { 4 });
        let end = if way == 3 || !self.has_a_session {
            ChangeEnd::DidNotRun(NotRun::NoConnection)
        } else {
            if is_new && is_current {
                self.truth["answer"] = "Approve".into();
                self.truth["answeredAt"] = 5_000.into();
                self.truth["resolution"] = match self.truth["hireDecision"]["action"].as_str() {
                    Some("hire") => "started".into(),
                    _ => "retired".into(),
                };
                self.recorded += 1;
            }
            let body = match is_current {
                true => json!({ "ok": true, "alreadyAnswered": !is_new, "request": self.truth }),
                false => json!({ "ok": false, "code": "ask_revised", "request": self.truth }),
            };
            match way {
                2 => ChangeEnd::Unknown(UnknownCause::ConnectionEnded),
                _ => ran(&body),
            }
        };
        self.bench.change_ends(end);
    }

    fn is_open(&self) -> bool {
        self.truth.get("answeredAt").is_none()
    }

    fn presses(&mut self) {
        let Some(place) = self.looked_at.len().checked_sub(1) else {
            return;
        };
        let place = self.random.below(place + 1);
        let page = self.looked_at[place].clone();
        let before = self.bench.changes.len();
        let now = self.bench.page().proposal;
        self.bench.says_yes_to(page.number);
        if self.bench.changes.len() > before {
            assert!(is_offered(&page) && is_named(&page), "{page:?}");
            let (seen, now) = (page.proposal.expect("one"), now.expect("one"));
            assert!(seen.proposes_the_same(&now), "it wasn't on the page");
        }
    }

    fn step(&mut self) {
        match self.random.below(16) {
            0..=2 if self.number.is_some() => self.presses(),
            3..=5 => self.a_look_ends(false),
            6 => self.a_change_ends(false),
            7 | 8 => {
                let head = ["Juniper", "Tally"][self.random.below(2)];
                let project = [None, Some("Harbour walk"), Some("Harbour")][self.random.below(3)];
                let mut seen = fonsos(head, project);
                if self.random.once_in(4) {
                    seen.fonsos.remove(self.random.below(2));
                    seen.are_read = self.random.once_in(2);
                }
                self.bench.seen.names = Some(seen);
                self.bench.sees();
            }
            9 => {
                self.has_a_session = !self.has_a_session;
                self.bench.hear(match self.has_a_session {
                    true => Fact::SessionUp(1),
                    false => Fact::SessionDown(1),
                });
            }
            10 => {
                self.looked_at.clear();
                self.number = match self.number {
                    Some(_) => {
                        self.bench.does(Doing::closes);
                        None
                    }
                    None => Some(self.bench.opens("ask-1")),
                };
            }
            11 => {
                self.is_back = !self.is_back;
                match self.is_back {
                    true => self.bench.does(|doing, now| drop(doing.back(now))),
                    false => self.bench.does(Doing::front),
                };
            }
            12 if self.is_open() && self.random.once_in(3) => {
                let revision = self.truth["revision"].as_u64().expect("a number");
                self.truth["revision"] = (revision + 1).into();
                self.truth["whyItMatters"] = format!("Reason {revision}").into();
                self.bench.lists("ask-1", Some(&self.truth.clone()));
            }
            13 => {
                if let Some(number) = self.number {
                    self.bench.on_question(number, OnQuestion::TryNow);
                }
            }
            _ => {
                let span = self.random.below(8_000) as i64;
                self.bench.waits(span);
            }
        }
        self.looks();
    }

    /// Everything works again, and the person says yes to what they see.
    fn ends_well(&mut self) {
        if self.is_back {
            self.bench.does(Doing::front);
        }
        if !self.has_a_session {
            self.has_a_session = true;
            self.bench.hear(Fact::SessionUp(1));
        }
        self.bench.seen.names = Some(fonsos("Juniper", None));
        self.bench.sees();
        let number = self.number.take();
        let number = number.unwrap_or_else(|| self.bench.opens("ask-1"));
        self.number = Some(number);
        self.bench.on_question(number, OnQuestion::TryNow);
        for _ in 0..200 {
            let truth = self.is_open().then(|| self.truth.clone());
            self.bench.lists("ask-1", truth.as_ref());
            while !self.bench.looks.is_empty() {
                self.a_look_ends(true);
            }
            self.looks();
            let page = self.bench.page();
            if self.is_open() && page.state == State::Open {
                self.bench.says_yes();
            }
            self.a_change_ends(true);
            self.bench.waits(5 * SECOND);
            if !self.is_open() && matches!(self.bench.page().state, State::Settled(_)) {
                break;
            }
        }
        let page = self.bench.page();
        assert!(matches!(page.state, State::Settled(_)), "{page:?}");
        assert_eq!(self.recorded, 1, "one yes and not more");
    }
}

#[test]
fn a_proposal_ends_with_one_yes_and_never_with_a_name_missing() {
    let mut in_the_middle = BTreeSet::new();
    for case in 0..1_500 {
        let mut world = World::new(case);
        for _ in 0..80 {
            world.step();
        }
        if world.recorded == 1 {
            in_the_middle.insert(case);
        }
        world.ends_well();
    }
    // Otherwise the world above would only be a long way to the simple end.
    assert!(in_the_middle.len() > 100, "{}", in_the_middle.len());
}
