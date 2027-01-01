//! A project's page in the toy world. Each computer has two projects, which somebody else changes, too. Its answers have the form of
//! the recorded ones.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::Arc;

use phone_all::{OnProject, OpenProject, ProjectPage, Projects};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, Change, ComputerKey, Event, Facts, Failure, Feature, FleetRow, FonsoId, LONGEST_CHECK,
    Lane, Millis, Now, Number, Offers, Order, Random, Tap, TapEnd,
};
use phone_project::{
    Came, Ending, Fact, Member, Offers as Allows, PackNow, Page, Project, Step, Subject, Wish,
};
use phone_wire::operations::OPERATIONS;
use serde_json::{Value, json};

use crate::by_hand::{fonso, row, studio};

macro_rules! recorded {
    ($file:literal) => {
        include_str!(concat!("../../fixtures/", $file, ".json"))
    };
}

const PROJECTS: &str = recorded!("projects-place-v1/list");
const KINDS: &str = recorded!("project-kinds-v1/both");
const PACKS: &str = recorded!("catalog-installed-v1/memory-profiles");
const A_PACK: &str = recorded!("memory-pack-v1/set-pack-reply");

/// The projects that were recorded.
const IDS: [&str; 2] = ["pj-atlas", "pj-notes"];

/// The kinds that were recorded, and one memory pack for each of the first two.
const KIND: [&str; 3] = [
    "@cortexkit/domain-research",
    "@cortexkit/domain-software",
    "@example/domain-design",
];
const PACK: [&str; 2] = ["@cortexkit/memory-research", "@cortexkit/memory-swe"];

/// The first recorded answer of a file.
fn answer(file: &str) -> Value {
    let calls: Value = serde_json::from_str(file).expect("it's JSON");
    calls[0]["reply"]["result"].clone()
}

/// How a project stands: its kind and its chosen pack, by their places above.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Stand {
    kind: Option<usize>,
    pack: Option<usize>,
}

/// One computer.
struct There {
    projects: BTreeMap<&'static str, Stand>,
    /// The last part of the version of each pack.
    versions: [u32; 2],
    /// Whether it can count the memories.
    counts: bool,
}

type Reply = Result<Value, &'static str>;

impl There {
    fn pack(&self, at: usize) -> Value {
        let mut pack = answer(A_PACK)["pack"].clone();
        pack["name"] = PACK[at].into();
        pack["version"] = self.version(at).into();
        pack
    }

    fn version(&self, at: usize) -> String {
        format!("1.{}.0", self.versions[at])
    }

    fn stands(&self, id: &str, stand: Stand) -> Value {
        match stand.pack {
            None => json!({"project_id": id, "state": "unset"}),
            Some(at) => {
                let mut reply = answer(A_PACK);
                let members = reply.as_object_mut().expect("an object");
                members.retain(|name, _| name != "generation" && name != "noop");
                reply["project_id"] = id.into();
                reply["pack"] = self.pack(at);
                reply
            }
        }
    }

    fn answers(&self, operation: &str, params: &str) -> Reply {
        let params: Value = serde_json::from_str(params).expect("it's JSON");
        match operation {
            "enumerate" => {
                let mut reply = answer(PROJECTS);
                let projects = reply["projects"].as_array_mut().expect("a list");
                projects.retain(|one| {
                    let id = one["projectId"].as_str().expect("an id");
                    self.projects.contains_key(id)
                });
                return Ok(reply);
            }
            "project.kinds" => return Ok(answer(KINDS)),
            "catalog.installed" => {
                let mut reply = answer(PACKS);
                let rows = reply["packages"].as_array_mut().expect("a list");
                let mut row = rows[2].clone();
                rows.truncate(2);
                for (at, name) in PACK.iter().enumerate() {
                    row["name"] = (*name).into();
                    row["version"] = self.version(at).into();
                    row["title"] = format!("Memory {at}").into();
                    row["memory_profile"]["serves"] = json!([KIND[at], KIND[2]]);
                    rows.push(row.clone());
                }
                return Ok(reply);
            }
            _ => {}
        }
        let id = params["project_id"].as_str().expect("it names a project");
        let stand = *self.projects.get(id).ok_or("project_unknown")?;
        match operation {
            "project.get_domain" => {
                Ok(json!({"project_id": id, "domain": stand.kind.map(|at| KIND[at])}))
            }
            "project.get_pack" => Ok(self.stands(id, stand)),
            "project.pack_change_preview" => self.previews(id, stand, &params),
            _ => panic!("{operation} isn't a question"),
        }
    }

    fn previews(&self, id: &str, stand: Stand, params: &Value) -> Reply {
        let current = stand.pack.map(|at| self.pack(at));
        let mut reply = json!({"project_id": id, "current_pack": current, "target_pack": null});
        if let Some(name) = params["name"].as_str() {
            let at = PACK.iter().position(|pack| *pack == name).expect("a pack");
            if params["version"] != self.version(at) {
                return Err("pin_conflict");
            }
            reply["target_pack"] = self.pack(at);
        } else if self.counts {
            let kind = match params.get("domain") {
                Some(kind) => KIND.iter().position(|its| kind == its),
                None => stand.kind,
            };
            reply["default"] = match kind {
                Some(2) => json!({"state": "unresolved"}),
                kind => {
                    // Without a kind it's the built-in one.
                    let at = kind.unwrap_or(1);
                    let by = kind.map_or("bundled_default", |_| "domain_default");
                    json!({"state": "chosen", "selected_by": by, "name": PACK[at], "version": self.version(at)})
                }
            };
        }
        match self.counts {
            true => reply["affected"] = 3.into(),
            false => reply["count_unavailable"] = json!({"reason": "capability_absent"}),
        }
        Ok(reply)
    }

    fn changes(&mut self, id: &str, wish: &Wish) -> Reply {
        let stand = *self.projects.get(id).ok_or("project_unknown")?;
        let place = |all: &[&str], name: &str| all.iter().position(|its| *its == name);
        let mut next = stand;
        match wish {
            Wish::Kind(kind) => next.kind = kind.as_ref().and_then(|kind| place(&KIND, kind)),
            Wish::DefaultPack => next.pack = None,
            Wish::Pack(pack) => {
                next.pack = place(&PACK, &pack.name);
                let at = next.pack.expect("it's one of them");
                if *pack.version != *self.version(at) {
                    return Err("pin_conflict");
                }
            }
        }
        *self.projects.get_mut(id).expect("it's there") = next;
        let mut reply = match wish {
            Wish::Kind(kind) => json!({"project_id": id, "domain": kind.as_deref()}),
            _ => self.stands(id, next),
        };
        reply["noop"] = (stand == next).into();
        Ok(reply)
    }
}

struct Computers {
    all: BTreeMap<ComputerKey, There>,
    opened: Option<OpenProject>,
    /// The person has said yes to these, and no computer has got them yet.
    wanted: Vec<(OpenProject, Wish)>,
    keys: BTreeSet<String>,
    unwanted: Option<String>,
    /// How many changes have reached a computer, in all lives together.
    taps: Rc<Cell<usize>>,
}

fn key_of(at: usize) -> ComputerKey {
    format!("{at:064x}").into()
}

/// What a change on its way says, if each member is there that the computer wants, and no other one.
fn wish_of(call: &Call) -> (String, Wish, String) {
    let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
    let text = |name: &str| params[name].as_str().map(str::to_owned);
    let (wish, members) = match call.operation {
        "project.set_domain" => {
            assert!(params.get("domain").is_some(), "no kind is a null");
            (Wish::Kind(text("domain").map(Into::into)), 3)
        }
        "project.set_pack" => {
            let pack = phone_project::PackId {
                name: text("name").expect("a name").into(),
                version: text("version").expect("a version").into(),
            };
            (Wish::Pack(pack), 4)
        }
        "project.clear_pack" => (Wish::DefaultPack, 2),
        other => panic!("{other} isn't a change"),
    };
    assert_eq!(params.as_object().map(serde_json::Map::len), Some(members));
    let id = text("project_id").expect("it names a project");
    (id, wish, text("request_key").expect("it has a key"))
}

fn said(reply: Reply) -> Said {
    match reply {
        Ok(result) => Said::Body(json!({ "result": result }).to_string().into()),
        Err(code) => Said::Refused(code),
    }
}

impl Computers {
    fn new(dice: &mut Dice, taps: &Rc<Cell<usize>>) -> Self {
        let there = |at| {
            let mut stand = || Stand {
                kind: Some(dice.below(4)).filter(|kind| *kind < 3),
                pack: Some(dice.below(4)).filter(|pack| *pack < 2),
            };
            let projects = IDS.map(|id| (id, stand())).into();
            let there = There {
                projects,
                versions: [0, 1],
                counts: true,
            };
            (key_of(at), there)
        };
        Self {
            all: (1..=3).map(there).collect(),
            opened: None,
            wanted: Vec::new(),
            keys: BTreeSet::new(),
            unwanted: None,
            taps: taps.clone(),
        }
    }
}

impl Toy for Computers {
    type Feature = Projects;

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenProject> {
        // Mostly the person stays for a while, or no change would ever get to its end.
        if self.opened.is_some() && !dice.once_in(6) {
            return None;
        }
        let computer = dice.one_of(&facts.computers)?.key.clone();
        let project = (*dice.one_of(&IDS)?).into();
        self.opened = Some(OpenProject { computer, project });
        self.opened.clone()
    }

    fn does(&mut self, page: &ProjectPage, dice: &mut Dice) -> Option<OnProject> {
        let page = &page.page;
        match &page.step {
            Some(Step::Ask(question)) if !dice.once_in(4) => {
                let opened = self.opened.clone().expect("a page is open");
                self.wanted.push((opened, question.subject.wish()));
                return Some(OnProject::Confirm(question.id));
            }
            Some(Step::NotKnown { .. }) if dice.once_in(2) => {
                return Some(OnProject::CheckStatus);
            }
            // Mostly the person waits for what they have chosen.
            Some(Step::Checking(_) | Step::Sending(_)) if !dice.once_in(6) => return None,
            Some(_) if dice.once_in(4) => return Some(OnProject::Dismiss),
            _ => {}
        }
        let lists = [&page.kinds, &page.packs].into_iter().flatten().flatten();
        let mut subjects: Vec<&Subject> = lists.map(|choice| &choice.subject).collect();
        subjects.extend(&page.back);
        let subject = dice.one_of(&subjects)?;
        Some(OnProject::Choose((*subject).clone()))
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        said(self.all[computer].answers(call.operation, &call.params))
    }

    fn frame(&mut self, _: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        None
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let (id, wish, key) = wish_of(call);
        self.taps.set(self.taps.get() + 1);
        let opened = OpenProject {
            computer: computer.clone(),
            project: id.as_str().into(),
        };
        let its = (opened, wish);
        match self.wanted.iter().position(|wanted| *wanted == its) {
            Some(at) => _ = self.wanted.remove(at),
            None => self.unwanted = Some(format!("nobody has said yes to {its:?}")),
        }
        if key.len() != 32 || !self.keys.insert(key) {
            self.unwanted = Some("a key came twice".to_owned());
        }
        let there = self.all.get_mut(computer).expect("it's one of them");
        said(there.changes(&id, &its.1))
    }

    fn moves(&mut self, dice: &mut Dice) {
        let there = self.all.get_mut(&key_of(dice.below(3) + 1));
        let there = there.expect("it's one of them");
        let id = dice.one_of(&IDS).copied().expect("there are two");
        let what = dice.below(12);
        match (what, there.projects.get_mut(id)) {
            // It comes back with the next change of it.
            (0, _) => _ = there.projects.remove(id),
            (_, None) => _ = there.projects.insert(id, Stand::default()),
            (1..=4, Some(its)) => its.kind = Some(dice.below(4)).filter(|kind| *kind < 3),
            (5..=8, Some(its)) => its.pack = Some(dice.below(3)).filter(|pack| *pack < 2),
            (9 | 10, _) => there.versions[dice.below(2)] += 1,
            _ => there.counts = !there.counts,
        }
    }

    fn row(&self, fonso: &FonsoId) -> Option<Arc<FleetRow>> {
        row(
            fonso,
            &json!({"project": {"id": project_of(fonso), "name": "garden"}}),
        )
    }

    fn holds(&self, _: Option<&ProjectPage>, _: &Facts) -> Result<(), String> {
        self.unwanted.clone().map_or(Ok(()), Err)
    }

    fn is_right(
        &self,
        what: &OpenProject,
        page: &ProjectPage,
        facts: &Facts,
    ) -> Result<(), String> {
        let Some(computer) = facts.computer_with_key(&what.computer) else {
            return Err("the page outlives its computer".to_owned());
        };
        if page.fonsos != facts.fonsos || page.mark != computer.name.mark {
            return Err("the names are others".to_owned());
        }
        let there = &self.all[&what.computer];
        let page = &page.page;
        let stand = there.projects.get(&*what.project).copied();
        self.step_is_right(page, stand)?;

        // The kind and the pack against the computer, without the rules between them.
        if let Some(stand) = stand {
            let kind = match &page.kind {
                Fact::Is { value: kind } => kind.as_ref().map(|kind| kind.id.to_string()),
                other => return Err(format!("the kind is {other:?}")),
            };
            let pack = match &page.pack {
                Fact::Is {
                    value: PackNow::Chosen { pack, .. },
                } => Some((pack.id.name.to_string(), pack.id.version.to_string())),
                Fact::Is {
                    value: PackNow::Default(_),
                } => None,
                other => return Err(format!("the pack is {other:?}")),
            };
            let its_pack = (stand.pack).map(|at| (PACK[at].to_owned(), there.version(at)));
            if kind.as_deref() != stand.kind.map(|at| KIND[at]) || pack != its_pack {
                return Err(format!(
                    "it's {stand:?}, and the page has {kind:?} {pack:?}"
                ));
            }
        }

        // And the whole page against that of a phone that has got every answer in this moment.
        let mut truth = truth(there, what, page, members_of(what, facts));
        let mut shown = Page::clone(page);
        if let Some(back) = shown.back.take() {
            let mut offered = [&shown.kinds, &shown.packs].into_iter().flatten().flatten();
            if !offered.any(|one| one.subject == back && !one.is_current) {
                return Err(format!("{back:?} isn't offered"));
            }
        }
        shown.step = None;
        truth.step = None;
        match shown == truth {
            true => Ok(()),
            false => Err(format!("the page is {shown:?} and not {truth:?}")),
        }
    }
}

impl Computers {
    fn step_is_right(&self, page: &Page, stand: Option<Stand>) -> Result<(), String> {
        let is_so = |subject: &Subject| {
            stand.is_some_and(|stand| match subject.wish() {
                Wish::Kind(kind) => kind.as_deref() == stand.kind.map(|at| KIND[at]),
                Wish::Pack(pack) => Some(&*pack.name) == stand.pack.map(|at| PACK[at]),
                Wish::DefaultPack => stand.pack.is_none(),
            })
        };
        match &page.step {
            Some(Step::Checking(_) | Step::Sending(_)) => {
                Err(format!("it waits for ever: {:?}", page.step))
            }
            Some(Step::Ask(question)) if stand.is_none() || is_so(&question.subject) => {
                Err(format!("nobody has to say yes to {question:?}"))
            }
            Some(Step::NotKnown {
                question,
                is_looking,
            }) if *is_looking || is_so(&question.subject) => {
                Err(format!("it's known by now: {question:?}"))
            }
            _ => Ok(()),
        }
    }
}

/// One half of the Fonsos works in each project.
fn project_of(fonso: &FonsoId) -> &'static str {
    let is_odd = fonso.as_str().ends_with(['1', '3', '5', '7', '9']);
    IDS[usize::from(is_odd)]
}

/// Who works in the project on its computer, by their names.
fn members_of(what: &OpenProject, facts: &Facts) -> Vec<Member> {
    let on = facts.computer_with_key(&what.computer).map(|its| its.id);
    let here = facts.fonsos.iter().filter(|its| its.on == on);
    let here = here.filter(|its| *project_of(&its.id) == *what.project);
    let mut members: Vec<Member> = here
        .map(|its| Member {
            id: its.id.clone(),
            name: its.name.clone().expect("each has one"),
            leads: its.leads,
        })
        .collect();
    members.sort_by(|a, b| a.name.cmp(&b.name));
    members
}

fn truth(there: &There, what: &OpenProject, shown: &Page, members: Vec<Member>) -> Page {
    let mut project = Project::new(what.project.clone(), shown.computer.clone());
    project.set_members(Some(members));
    project.set_offers(Allows::of(|_| true));
    let mut asks = project.read().asks;
    while let Some(ask) = asks.pop() {
        let todo = match there.answers(ask.operation, &ask.params) {
            Ok(body) => project.heard(ask.id, Came::Answer(body.to_string().as_bytes())),
            Err(code) => project.heard(ask.id, Came::Refused(code)),
        };
        assert_eq!(todo.unexpected, None, "{}", ask.operation);
        asks.extend(todo.asks);
    }
    let mut page = project.page();
    page.back = None;
    if there.projects.contains_key(&*what.project) {
        return page;
    }
    // The page of a project that is gone keeps its last name, and what it says beside that nobody can check.
    page.name = shown.name.clone();
    page
}

#[test]
fn a_projects_page_keeps_every_promise() {
    let taps = Rc::<Cell<usize>>::default();
    run(|dice| Computers::new(dice, &taps), 0..1_000);
    let taps = taps.get();
    // Few, because in most lives the app ends before the computer is there and everything was read, asked and compared.
    assert!(taps > 0, "the cases have to happen");
}

/// What a computer of today offers.
fn everything() -> Offers {
    let all = OPERATIONS.iter();
    let all = all.map(|(service, operation, _)| (*service, *operation));
    Offers::new(all, true)
}

/// A page on a computer that answers at once, in a phone whose every order can be looked at.
struct Bench {
    feature: Projects,
    facts: Arc<Facts>,
    there: There,
    now: Millis,
    page: Option<ProjectPage>,
    asks: Vec<(Number, Call)>,
    taps: Vec<Tap>,
    has_ended: bool,
}

fn atlas() -> OpenProject {
    OpenProject {
        computer: "studio".into(),
        project: IDS[0].into(),
    }
}

impl Bench {
    fn new(session: Option<u64>) -> Self {
        let mut facts = Facts::clone(&studio(everything()));
        let mut computer = facts.computers[0].clone();
        computer.session = session;
        facts.computers = [computer].into();
        let mut bench = Self {
            feature: Projects::new(Random::system()),
            facts: Arc::new(facts),
            there: There {
                projects: IDS.map(|id| (id, Stand::default())).into(),
                versions: [0, 1],
                counts: true,
            },
            now: 1_000_000,
            page: None,
            asks: Vec::new(),
            taps: Vec::new(),
            has_ended: false,
        };
        bench.hears(Event::Opened(7, atlas()));
        bench
    }

    fn hears(&mut self, event: Event<OpenProject, OnProject>) {
        let now = Now {
            steady: self.now,
            real: self.now,
        };
        for order in self.feature.hears(event, &self.facts, now) {
            match order {
                Order::Ask { number, call, .. } => self.asks.push((number, call)),
                Order::Shows(_, page) => self.page = Some(page),
                Order::Forget(number) => self.asks.retain(|(its, _)| *its != number),
                Order::Tap(tap) => self.taps.push(tap),
                Order::Ends(7, None) => self.has_ended = true,
                other => panic!("{other:?}"),
            }
        }
    }

    fn is_answered(&mut self) {
        while let Some((number, call)) = self.asks.pop() {
            let reply = self.there.answers(call.operation, &call.params);
            let body = reply.expect("it refuses nothing").to_string();
            self.hears(Event::Answered(number, Ok(body.into())));
        }
    }

    fn knows(&mut self, change: impl FnOnce(&mut Facts)) {
        let mut facts = Facts::clone(&self.facts);
        change(&mut facts);
        self.facts = Arc::new(facts);
        self.hears(Event::Facts);
    }

    fn page(&self) -> &Page {
        &self.page.as_ref().expect("it's shown at once").page
    }

    /// The person chooses this kind and says yes to the question.
    fn says_yes_to(&mut self, kind: usize) {
        let kinds = self.page().kinds.iter().flatten();
        let mut subjects = kinds.map(|choice| choice.subject.clone());
        let is_it = |its: &Subject| its.wish() == Wish::Kind(Some(KIND[kind].into()));
        let subject = subjects.find(is_it).expect("it's offered");
        self.hears(Event::Input(7, OnProject::Choose(subject)));
        self.is_answered();
        let Some(Step::Ask(question)) = self.page().step.clone() else {
            panic!("a question: {:?}", self.page().step);
        };
        self.hears(Event::Input(7, OnProject::Confirm(question.id)));
    }
}

#[test]
fn a_yes_goes_once_and_at_once_and_waits_for_the_check_on_the_computer() {
    let mut bench = Bench::new(Some(1));
    bench.is_answered();
    bench.says_yes_to(0);
    assert!(bench.taps.is_empty(), "it's compared first");
    bench.is_answered();
    let [tap] = &bench.taps[..] else {
        panic!("one tap: {:?}", bench.taps);
    };
    let Change::Call {
        call, lane, check, ..
    } = &tap.change
    else {
        panic!("a call of its own");
    };
    assert_eq!((lane, check), (&Lane::Free, &Some(LONGEST_CHECK)));
    assert_eq!(tap.until, Some(bench.now + 5_000));
    let (id, wish, _) = wish_of(call);
    assert_eq!((&*id, wish), (IDS[0], Wish::Kind(Some(KIND[0].into()))));

    // Nobody knows its end. The page reads how the project stands, and sends nothing again.
    let number = tap.number;
    bench.there.projects.insert(
        IDS[0],
        Stand {
            kind: Some(0),
            pack: None,
        },
    );
    bench.hears(Event::Tapped(number, TapEnd::MayHaveRun));
    assert!(matches!(bench.page().step, Some(Step::NotKnown { .. })));
    bench.is_answered();
    let is_saved = matches!(
        bench.page().step,
        Some(Step::Ended {
            ending: Ending::Saved,
            ..
        })
    );
    assert!(is_saved, "{:?}", bench.page().step);
    assert_eq!(bench.taps.len(), 1);
}

/// Whoever unlocks the phone may be somebody else, so a yes that is still being compared doesn't go any more.
#[test]
fn a_yes_that_hasnt_left_ends_when_the_phone_is_locked() {
    let mut bench = Bench::new(Some(1));
    bench.is_answered();
    bench.says_yes_to(0);
    // One half of the comparison is there already.
    let (number, call) = bench.asks.remove(0);
    let body = bench.there.answers(call.operation, &call.params);
    let body = body.expect("it answers").to_string();
    bench.hears(Event::Answered(number, Ok(body.into())));
    bench.hears(Event::Locked);
    let is_not_sent = |bench: &Bench| {
        matches!(
            bench.page().step,
            Some(Step::Ended {
                ending: Ending::NotSent,
                ..
            })
        )
    };
    assert!(is_not_sent(&bench), "{:?}", bench.page().step);
    bench.is_answered();
    bench.now += 30_000;
    bench.hears(Event::Wakes);
    bench.is_answered();
    assert!(bench.taps.is_empty() && is_not_sent(&bench));
}

/// Without a session the page waits half a minute, and then says that nothing could be read. It's read as soon as there is one.
#[test]
fn a_computer_without_a_session_is_waited_for_like_for_a_tap() {
    let mut bench = Bench::new(None);
    assert_eq!(bench.page().kind, Fact::Reading);
    bench.now += 30_000;
    assert!(bench.feature.wake_at().is_some_and(|at| at <= bench.now));
    bench.hears(Event::Wakes);
    assert_eq!(bench.page().kind, Fact::CantRead { last: None });
    assert!(bench.asks.is_empty());
    let has_session = |facts: &mut Facts| {
        let mut computer = facts.computers[0].clone();
        computer.session = Some(1);
        facts.computers = [computer].into();
    };
    bench.knows(has_session);
    // The two about the project, the list, the kinds and the packs: each once.
    assert_eq!(bench.asks.len(), 5);
    bench.is_answered();
    assert_eq!(bench.page().kind, Fact::Is { value: None });
}

/// The page is read again every 30 seconds while it's seen, and when it's seen again.
#[test]
fn only_a_page_that_is_seen_is_read_again() {
    let mut bench = Bench::new(Some(1));
    bench.is_answered();
    bench.now += 30_000;
    bench.hears(Event::Wakes);
    assert!(
        bench
            .asks
            .iter()
            .any(|(_, call)| call.operation == "enumerate")
    );
    bench.is_answered();
    bench.knows(|facts| facts.in_front = false);
    assert_eq!(bench.feature.wake_at(), None);
    assert!(bench.asks.is_empty());
    bench.knows(|facts| facts.in_front = true);
    assert!(!bench.asks.is_empty());
}

/// An answer that is too long for the phone never comes, and ends like one that was lost.
#[test]
fn what_is_too_long_is_said_not_to_be_read_and_is_asked_for_with_pauses() {
    let mut bench = Bench::new(Some(1));
    let mut asked = 0;
    let until = bench.now + 600_000;
    loop {
        while let Some((number, _)) = bench.asks.pop() {
            asked += 1;
            bench.now += 100;
            bench.hears(Event::Answered(number, Err(Failure::Lost)));
        }
        match bench.feature.wake_at() {
            Some(next) if next <= until => bench.now = bench.now.max(next),
            _ => break,
        }
        bench.hears(Event::Wakes);
    }
    assert_eq!(bench.page().folders, Fact::CantRead { last: None });
    assert_eq!(bench.page().kind, Fact::CantRead { last: None });
    assert!(
        (25..=105).contains(&asked),
        "{asked} questions in ten minutes"
    );
}

/// Each page counts its questions and calls from the beginning, so nothing of an earlier one may reach the next.
#[test]
fn the_end_of_a_change_of_an_earlier_page_doesnt_reach_the_next_one() {
    let mut bench = Bench::new(Some(1));
    bench.is_answered();
    bench.says_yes_to(0);
    bench.is_answered();
    let first = bench.taps[0].number;
    bench.hears(Event::Closed(7));
    bench.hears(Event::Opened(8, atlas()));
    bench.is_answered();
    bench.says_yes_to(0);
    bench.is_answered();
    assert_eq!(bench.taps.len(), 2);
    bench.hears(Event::Tapped(first, TapEnd::NotSent));
    assert!(matches!(bench.page().step, Some(Step::Sending(_))));
}

#[test]
fn a_page_goes_with_its_computer() {
    let mut bench = Bench::new(Some(1));
    bench.knows(|facts| facts.computers = [].into());
    assert!(bench.has_ended && bench.asks.is_empty());
}

#[test]
fn who_works_in_it_comes_from_the_rows_of_its_computer() {
    let mut bench = Bench::new(Some(1));
    let of = |id: &str, name: &str, on: u32, project: Value| {
        let mut its = fonso(id, name, Some(phone_feature::ComputerId(on)));
        its.row = row(&its.id, &json!({ "project": project }));
        its
    };
    let mut lead = of("b", "Birch", 1, json!({"id": IDS[0]}));
    lead.leads = true;
    let cedar = of("c", "Cedar", 1, json!({"id": IDS[0]}));
    let other = of("a", "Alder", 1, json!({"id": IDS[1]}));
    let elsewhere = of("d", "Dogwood", 2, json!({"id": IDS[0]}));
    let everybody = [cedar.clone(), other, elsewhere, lead];
    bench.knows(|facts| facts.fonsos = everybody.clone().into());
    let names = |bench: &Bench| match &bench.page().members {
        Fact::Is { value: members } => members.iter().map(|its| its.name.to_string()).collect(),
        other => vec![format!("{other:?}")],
    };
    assert_eq!(names(&bench), ["Birch", "Cedar"]);

    // Nobody knows yet where somebody works who has only just come, so the list stays as it was.
    let newcomer = fonso("e", "Elm", Some(phone_feature::ComputerId(1)));
    let with = |one: phone_feature::Fonso| everybody.iter().cloned().chain([one]).collect();
    bench.knows(|facts| facts.fonsos = with(newcomer.clone()));
    assert_eq!(names(&bench), ["Birch", "Cedar"]);

    // What the computer says of it can't be read, and it could work here.
    let strange = of("e", "Elm", 1, json!(["not a project"]));
    bench.knows(|facts| facts.fonsos = with(strange));
    assert!(matches!(
        bench.page().members,
        Fact::CantRead { last: None }
    ));
}
