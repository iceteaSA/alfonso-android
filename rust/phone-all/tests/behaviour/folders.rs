//! The folders of a computer and their approvals, in the toy world.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::Arc;

use phone_all::{Folders, FoldersPage, OnFolders};
use phone_feature::causes::Language;
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, Computer, ComputerKey, Event, Facts, Failure, Feature, Number, Offer, Order, Random,
    TapEnd,
};
use phone_folders::{Kind, Part, PathStep, Row, SheetState, State, TappedState, Trouble, Why};
use serde_json::{Value, json};

use crate::by_hand::{PAGE, Phone, computer, facts, not_there, words as first_sentence};

/// Every toy list has the form of this sample.
const LISTS: &str = include_str!("../../fixtures/projects-place-v1.16/list.json");
/// And every answer to a toy approval has the form of one in here.
const APPROVALS: &str = include_str!("../../fixtures/projects-place-v1.16/approve-confirmed.json");

#[derive(Clone, Debug)]
struct Place {
    kind: Kind,
    /// A number that no other folder has. Its workspace or project and its registration are named by it.
    number: usize,
    name: String,
    path: String,
    is_approved: bool,
}

impl Place {
    fn owner(&self) -> String {
        match self.kind {
            Kind::Workspace => format!("wk-{}", self.number),
            Kind::Project => format!("pj-{}", self.number),
        }
    }

    fn registration(&self) -> String {
        match self.kind {
            Kind::Workspace => format!("unix:1:{}", self.number),
            Kind::Project => format!("{:032x}", self.number),
        }
    }
}

/// The answers of the samples, to be filled in.
struct Samples {
    list: Value,
    workspace: Value,
    project: Value,
    workspace_approved: Value,
    project_approved: Value,
}

impl Samples {
    fn new() -> Self {
        let cases = |text| serde_json::from_str::<Vec<Value>>(text).expect("it's a list of cases");
        let lists = cases(LISTS);
        let mut list = lists[0]["reply"].clone();
        let approvals = cases(APPROVALS);
        let approved = |name: &str| {
            let case = approvals.iter().find(|its| its["case"] == name);
            case.expect("there is such a case")["reply"].clone()
        };
        Self {
            workspace: list["result"]["workspaces"][0].take(),
            project: list["result"]["projects"][0].take(),
            list,
            workspace_approved: approved("workspace-checked-match-phone"),
            project_approved: approved("root-checked-match-phone"),
        }
    }

    fn list(&self, places: &[Place]) -> Value {
        let of = |kind| {
            let places = places.iter().filter(move |its| its.kind == kind);
            places.map(|its| self.entry(its)).collect::<Vec<Value>>()
        };
        let mut list = self.list.clone();
        list["result"]["workspaces"] = json!(of(Kind::Workspace));
        list["result"]["projects"] = json!(of(Kind::Project));
        list
    }

    fn entry(&self, place: &Place) -> Value {
        let state = if place.is_approved {
            "approved"
        } else {
            "unapproved"
        };
        let mut entry = match place.kind {
            Kind::Workspace => self.workspace.clone(),
            Kind::Project => self.project.clone(),
        };
        entry["name"] = json!(place.name);
        match place.kind {
            Kind::Workspace => {
                entry["workspaceId"] = json!(place.owner());
                entry["root"] = json!(place.path);
                entry["fileId"] = json!(place.registration());
                entry["approval"]["state"] = json!(state);
            }
            Kind::Project => {
                entry["projectId"] = json!(place.owner());
                entry["roots"] = json!([place.path]);
                let record = &mut entry["rootRecords"][0];
                record["root"] = json!(place.path);
                record["registrationEpoch"] = json!(place.registration());
                record["approval"]["state"] = json!(state);
            }
        }
        entry
    }

    fn approved(&self, place: &Place) -> Value {
        let mut answer = match place.kind {
            Kind::Workspace => self.workspace_approved.clone(),
            Kind::Project => self.project_approved.clone(),
        };
        let its = &mut answer["result"];
        match place.kind {
            Kind::Workspace => {
                its["workspaceId"] = json!(place.owner());
                its["root"] = json!(place.path);
            }
            Kind::Project => {
                its["canonicalRoot"] = json!(place.path);
                its["registrationEpoch"] = json!(place.registration());
            }
        }
        answer
    }
}

/// Which folder somebody means: on which computer, whose, and where.
type Meant = (ComputerKey, Kind, String);

/// What has happened in any of the lives. A world in which something never happens proves nothing about it.
type Reached = Rc<RefCell<BTreeMap<String, usize>>>;

/// What the computers have. The first of them is older, and refuses the path of a workspace's folder.
struct Computers {
    samples: Samples,
    places: BTreeMap<ComputerKey, Vec<Place>>,
    last: usize,
    /// For which folders the person has said yes on a sheet.
    wished: BTreeSet<Meant>,
    wrong: Option<String>,
    reached: Reached,
}

fn key(number: usize) -> ComputerKey {
    format!("{number:064x}").into()
}

fn words(parts: &[Part]) -> String {
    let one = |part: &Part| match part {
        Part::Words(words) => words.clone(),
        Part::Code(code) => format!("[{code}]"),
        Part::Lookalike(text) => text.clone(),
    };
    parts.iter().map(one).collect()
}

fn path(steps: &[PathStep]) -> String {
    steps.iter().map(|step| words(&step.parts)).collect()
}

fn rows(page: &FoldersPage) -> impl Iterator<Item = (Kind, &Row)> {
    let workspaces = page.its.workspaces.iter();
    let projects = page.its.projects.iter();
    let workspaces = workspaces.map(|row| (Kind::Workspace, row));
    workspaces.chain(projects.map(|row| (Kind::Project, row)))
}

impl Computers {
    fn new(dice: &mut Dice, reached: &Reached) -> Self {
        let mut computers = Self {
            samples: Samples::new(),
            places: BTreeMap::new(),
            last: 0,
            wished: BTreeSet::new(),
            wrong: None,
            reached: reached.clone(),
        };
        for _ in 0..10 {
            computers.moves(dice);
        }
        computers
    }

    fn reaches(&self, what: String) {
        *self.reached.borrow_mut().entry(what).or_default() += 1;
    }

    fn of(&self, computer: &ComputerKey) -> &[Place] {
        self.places
            .get(computer)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
}

impl Toy for Computers {
    type Feature = Folders;

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<ComputerKey> {
        // An approval takes several steps, so they mostly stay on the page that they have.
        if !dice.once_in(4) {
            return None;
        }
        let approves = |its: &&Computer| {
            let its = its.offers.of("entorhinal", "approve_root_confirmed");
            its == Offer::Yes
        };
        let all: Vec<&Computer> = facts.computers.iter().collect();
        let able: Vec<&Computer> = all.iter().copied().filter(approves).collect();
        // And mostly they go where they can do something.
        let from = match able.is_empty() || dice.once_in(4) {
            true => &all,
            false => &able,
        };
        Some(dice.one_of(from)?.key.clone())
    }

    fn does(&mut self, page: &FoldersPage, dice: &mut Dice) -> Option<OnFolders> {
        if let Some(sheet) = &page.its.sheet {
            if dice.once_in(5) {
                return Some(OnFolders::Dismiss);
            }
            if sheet.state == SheetState::Ready {
                let folder = (page.its.computer.clone(), sheet.kind, path(&sheet.path));
                self.wished.insert(folder);
                return Some(OnFolders::Approve(sheet.id));
            }
            return None;
        }
        if dice.once_in(6) {
            return Some(OnFolders::Look);
        }
        let rows = rows(page).map(|(_, row)| row);
        // Mostly one that has the button.
        let is_any = dice.once_in(5);
        let rows: Vec<&Row> = rows
            .filter(|row| is_any || row.state == State::ToApprove)
            .collect();
        Some(OnFolders::Press(dice.one_of(&rows)?.key.clone()))
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        if (call.operation, call.params.as_str()) != ("enumerate", "{}") {
            self.wrong = Some(format!("{} with {}", call.operation, call.params));
        }
        let list = self.samples.list(self.of(computer));
        Said::Body(list.to_string().into())
    }

    fn frame(&mut self, _: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        None
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let mut params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let params = params.as_object_mut().expect("they have members");
        let mut take = |name: &str| {
            let value = params.remove(name)?;
            Some(value.as_str().expect("it's a text").to_owned())
        };
        let (kind, owner, path, registration) = match call.operation {
            "approve_root_confirmed" => {
                let number = take("expected_registration_epoch");
                (Kind::Project, None, take("root"), number)
            }
            _ => {
                let (id, file) = (take("workspaceId"), take("expected_file_id"));
                (Kind::Workspace, id, take("expected_root"), file)
            }
        };
        let is_older = *computer == key(1);
        if !params.is_empty() || (is_older && kind == Kind::Workspace && path.is_some()) {
            self.reaches("a path that it doesn't take".to_owned());
            return Said::Refused("invalid_params");
        }
        let places = self.places.entry(computer.clone()).or_default();
        let place = places.iter_mut().find(|its| {
            its.kind == kind
                && registration.as_ref() == Some(&its.registration())
                && owner.as_ref().is_none_or(|owner| *owner == its.owner())
                && path.as_ref().is_none_or(|path| *path == its.path)
        });
        let Some(place) = place else {
            return Said::Refused("operator_approval_stale");
        };
        place.is_approved = true;
        let names_path = path.is_some();
        let folder = (computer.clone(), kind, place.path.clone());
        if !self.wished.contains(&folder) {
            self.wrong = Some(format!("nobody has approved {folder:?}"));
        }
        let answer = self.samples.approved(place).to_string();
        self.reaches(format!("{kind:?} with its path: {names_path}"));
        Said::Body(answer.into())
    }

    fn moves(&mut self, dice: &mut Dice) {
        self.last += 1;
        let number = self.last;
        let places = self.places.entry(key(dice.below(3) + 1)).or_default();
        let what = dice.below(5);
        let count = places.len();
        if what > 2 && count > 0 {
            let at = dice.below(count);
            match what {
                3 => drop(places.remove(at)),
                _ => {
                    let its = &mut places[at];
                    its.is_approved = !its.is_approved;
                }
            }
            return;
        }
        // Few paths, so that a folder is registered again where another one was.
        let kind = [Kind::Workspace, Kind::Project][dice.below(2)];
        let path = format!("/work/{}", dice.below(4));
        places.retain(|its| (its.kind, &its.path) != (kind, &path));
        places.push(Place {
            kind,
            number,
            name: format!("Garden {}", number % 3),
            path,
            is_approved: dice.once_in(3),
        });
    }

    fn holds(&self, page: Option<&FoldersPage>, _: &Facts) -> Result<(), String> {
        if let Some(wrong) = &self.wrong {
            return Err(wrong.clone());
        }
        let Some(page) = page else { return Ok(()) };
        for row in rows(page).map(|(_, row)| row) {
            self.reaches(format!("{:?}", row.state));
        }
        for its in &page.its.tapped {
            self.reaches(format!("tapped {:?}", its.state));
        }
        if let Some(sheet) = &page.its.sheet {
            self.reaches(format!("sheet {:?}", sheet.state));
        }
        if page.is_starting {
            self.reaches("starting".to_owned());
        }
        let mut keys: Vec<_> = rows(page).map(|(_, row)| &row.key).collect();
        let count = keys.len();
        keys.sort();
        keys.dedup();
        match keys.len() == count {
            true => Ok(()),
            false => Err("two rows have the same key".to_owned()),
        }
    }

    fn is_right(
        &self,
        computer: &ComputerKey,
        page: &FoldersPage,
        facts: &Facts,
    ) -> Result<(), String> {
        let Some(its) = facts.computer_with_key(computer) else {
            return Err("the computer isn't paired any more, and its page is open".to_owned());
        };
        let here = (&page.on, page.is_starting, &page.its.computer);
        if here != (&its.name, false, computer) {
            return Err(format!("{here:?} isn't {its:?}"));
        }
        if page.its.is_reading {
            return Err("it's still reading".to_owned());
        }
        match page.its.trouble {
            None => {}
            // The page says that it couldn't be read, and has a button for that.
            Some(Trouble::NoAnswer) => return Ok(()),
            Some(trouble) => return Err(format!("{trouble:?}")),
        }
        let places = self.of(computer);
        let mut there: Vec<_> = places
            .iter()
            .map(|its| {
                let state = match its.is_approved {
                    true => State::Approved,
                    false => State::ToApprove,
                };
                (its.kind, its.name.clone(), its.path.clone(), state)
            })
            .collect();
        // The workspaces stand first, each kind in the order of the computer.
        there.sort_by_key(|its| its.0);
        let shown =
            rows(page).map(|(kind, row)| (kind, words(&row.name), path(&row.path), row.state));
        let shown: Vec<_> = shown.collect();
        if shown != there {
            return Err(format!("{there:?} are there, and the page has {shown:?}"));
        }
        if page.its.nothing != there.is_empty() || page.its.unreadable != 0 {
            return Err("it counts wrongly".to_owned());
        }
        let mut tapped = page.its.tapped.iter();
        if tapped.any(|its| !matches!(its.state, TappedState::Ended(_))) {
            return Err("an approval never ends".to_owned());
        }
        let Some(sheet) = &page.its.sheet else {
            return Ok(());
        };
        let mut waiting = there.iter().filter(|its| its.3 == State::ToApprove);
        let its = (sheet.kind, words(&sheet.name), path(&sheet.path));
        let is_there =
            waiting.any(|(kind, name, path, _)| (*kind, name, path) == (its.0, &its.1, &its.2));
        match sheet.state {
            // The folder on it can be another one at the same place by now.
            SheetState::Changed => Ok(()),
            SheetState::Ready if is_there => Ok(()),
            state => Err(format!("a sheet for {its:?} is {state:?}")),
        }
    }
}

#[test]
fn folders_keep_every_promise() {
    run(|dice| Computers::new(dice, &Reached::default()), 0..1_000);
}

/// Sessions with everything offered are rare in the toy world, so it takes many lives until each of these has happened. A world in which
/// something never happens proves nothing about it.
#[test]
#[ignore = "it takes minutes"]
fn folders_do_so_in_many_lives() {
    let reached = Reached::default();
    run(|dice| Computers::new(dice, &reached), 0..200_000);
    let reached = reached.borrow();
    let expected = [
        "starting",
        "Approved",
        "ToApprove",
        "Waiting",
        "Reading",
        "NotNow(Away)",
        "NotNow(NotOffered)",
        "sheet Reading",
        "sheet Ready",
        "sheet NotRead",
        "sheet Changed",
        "tapped Ended(Changed)",
        "a path that it doesn't take",
        "Workspace with its path: true",
        "Workspace with its path: false",
        "Project with its path: true",
    ];
    let never: Vec<_> = expected
        .iter()
        .filter(|its| !reached.contains_key(**its))
        .collect();
    assert!(never.is_empty(), "never seen: {never:?} in {reached:?}");
}

/// Why a computer has refused something, as it stands in the detail of the refusal.
type Because = Option<Value>;

fn disk_is_full() -> Because {
    let part = json!({"id": "entorhinal"});
    Some(json!([{
        "module": "cortexkit-store", "code": "disk_full", "group": "disk", "values": {"module": part}, "started": "no"
    }]))
}

fn needs_a_permission() -> Because {
    Some(json!([{"code": "a_word_of_tomorrow", "group": "permission", "started": "unknown"}]))
}

/// The sentence of this one names the computer.
fn is_not_installed() -> Because {
    let part = json!({"id": "aft"});
    Some(
        json!([{"module": "subc", "code": "part_not_installed", "group": "not_found", "values": {"module": part}}]),
    )
}

const NO_REASON: [(String, String); 0] = [];

const FULL: &str = "The disk is full";

fn detail(because: Because) -> Option<Vec<u8>> {
    let detail = json!({"causes": because?});
    Some(detail.to_string().into_bytes())
}

/// The page of a computer called studio, which answers only what a test says.
struct Studio {
    phone: Phone<Folders>,
    samples: Samples,
    asked: Vec<Number>,
    taps: Vec<Number>,
}

impl Studio {
    fn opened() -> Self {
        let its = facts(&[computer(1, "studio", Some(1))]);
        let key = its.computers[0].key.clone();
        let mut studio = Self {
            phone: Phone::new(Folders::new(Random::system()), its),
            samples: Samples::new(),
            asked: Vec::new(),
            taps: Vec::new(),
        };
        studio.hears(Event::Opened(PAGE, key));
        studio
    }

    fn hears(&mut self, event: Event<ComputerKey, OnFolders>) {
        for order in self.phone.hears(event) {
            match order {
                Order::Ask { number, .. } => self.asked.push(number),
                Order::Tap(tap) => self.taps.push(tap.number),
                other => panic!("nobody has asked for {other:?}"),
            }
        }
    }

    fn does(&mut self, what: OnFolders) {
        self.hears(Event::Input(PAGE, what));
    }

    /// Every question that is out gets this list.
    fn lists(&mut self, places: &[Place]) {
        let list = self.samples.list(places).to_string();
        for number in std::mem::take(&mut self.asked) {
            self.hears(Event::Answered(number, Ok(list.clone().into())));
        }
    }

    /// The question that is out gets no list.
    fn fails(&mut self, failure: Failure) {
        let number = self.asked.pop().expect("a question is out");
        self.hears(Event::Answered(number, Err(failure)));
    }

    fn refuses_the_list(&mut self, because: Because) {
        self.fails(Failure::Refused {
            code: "internal".to_owned(),
            detail: detail(because),
            message: None,
        });
    }

    /// The whole way of the person until the approval of this folder is out.
    fn approves(&mut self, folder: &Place, places: &[Place]) -> Number {
        let is_it = |row: &Row| path(&row.path) == folder.path;
        let key = rows(self.phone.page()).find(|(_, row)| is_it(row));
        let key = key.expect("it has a row").1.key.clone();
        self.does(OnFolders::Press(key));
        self.lists(places);
        let sheet = self.phone.page().its.sheet.as_ref().expect("a sheet");
        self.does(OnFolders::Approve(sheet.id));
        self.taps.pop().expect("the approval is out")
    }

    fn refuses(&mut self, tap: Number, code: &str, because: Because) {
        let end = TapEnd::Refused {
            code: code.to_owned(),
            detail: detail(because),
            message: None,
        };
        self.hears(Event::Tapped(tap, end));
    }

    /// Why the page says that there's no list, in its first sentence.
    fn why_no_list(&self) -> Option<String> {
        self.phone.page().trouble.as_deref().map(first_sentence)
    }

    /// The path of each row with a reason, and the first sentence of it.
    fn why_not_approved(&self) -> Vec<(String, String)> {
        let page = self.phone.page();
        let troubles = page.row_troubles.iter().map(|its| {
            let (_, row) = rows(page)
                .find(|(_, row)| row.key == its.row)
                .expect("its row");
            (path(&row.path), first_sentence(&its.trouble))
        });
        troubles.collect()
    }

    /// The same for the approvals whose folder has no row any more.
    fn why_not_approved_before(&self) -> Vec<(String, String)> {
        let page = self.phone.page();
        let troubles = page.tapped_troubles.iter();
        let troubles = troubles.map(|its| {
            (
                path(&page.its.tapped[its.at].path),
                first_sentence(&its.trouble),
            )
        });
        troubles.collect()
    }
}

fn project(number: usize, path: &str) -> Place {
    Place {
        kind: Kind::Project,
        number,
        name: format!("Garden {number}"),
        path: path.to_owned(),
        is_approved: false,
    }
}

#[test]
fn a_refused_list_has_the_reason_of_the_last_reading() {
    let mut studio = Studio::opened();
    studio.refuses_the_list(None);
    assert_eq!(studio.phone.page().its.trouble, Some(Trouble::Refused));
    assert_eq!(studio.why_no_list(), None);

    studio.does(OnFolders::Look);
    studio.refuses_the_list(disk_is_full());
    assert_eq!(studio.phone.page().its.trouble, Some(Trouble::Refused));
    let why = studio.why_no_list().expect("a reason");
    assert!(why.contains(FULL), "{why}");

    // A later end of a reading takes the reason away, also a refusal without one and one that can't be read.
    let unreadable = [
        None,
        Some(json!([])),
        Some(json!([{"group": "disk"}])),
        Some(json!("disk_full")),
    ];
    for because in unreadable {
        studio.does(OnFolders::Look);
        studio.refuses_the_list(because.clone());
        assert_eq!(studio.phone.page().its.trouble, Some(Trouble::Refused));
        assert_eq!(studio.why_no_list(), None, "{because:?}");
        studio.does(OnFolders::Look);
        studio.refuses_the_list(disk_is_full());
        assert!(studio.why_no_list().is_some());
    }
    studio.does(OnFolders::Look);
    studio.fails(Failure::NotThere(not_there("entorhinal")));
    assert_eq!(studio.phone.page().its.trouble, Some(Trouble::NoAnswer));
    assert_eq!(studio.why_no_list(), None);

    studio.does(OnFolders::Look);
    studio.refuses_the_list(disk_is_full());
    assert!(studio.why_no_list().is_some());
    studio.does(OnFolders::Look);
    studio.lists(&[project(1, "/work/garden")]);
    assert_eq!(studio.phone.page().its.trouble, None);
    assert_eq!(studio.why_no_list(), None);
}

#[test]
fn a_reason_follows_the_language_and_the_name_of_the_computer() {
    let garden = [project(1, "/work/garden")];
    let mut studio = Studio::opened();
    studio.lists(&garden);
    let tap = studio.approves(&garden[0], &garden);
    studio.refuses(tap, "not_now", is_not_installed());
    studio.lists(&garden);
    studio.does(OnFolders::Look);
    studio.refuses_the_list(is_not_installed());
    let both = |studio: &Studio| {
        let row = studio.why_not_approved().pop().expect("the row's reason").1;
        [studio.why_no_list().expect("the list's reason"), row]
    };
    for says in both(&studio) {
        assert!(says.contains("installed on studio"), "{says}");
    }

    let mut its = Facts::clone(&studio.phone.facts);
    let mut computers = its.computers.to_vec();
    Arc::make_mut(&mut computers[0].name).name = "attic".into();
    its.computers = computers.into();
    studio.phone.learns(its.clone());
    let english = both(&studio);
    for says in &english {
        assert!(says.contains("installed on attic"), "{says}");
    }

    its.language = Language::German;
    studio.phone.learns(its);
    for (german, english) in both(&studio).iter().zip(&english) {
        assert!(german.contains("attic"), "{german}");
        assert_ne!(german, english);
    }
}

#[test]
fn each_refused_approval_keeps_its_own_reason() {
    let (garden, shore) = (project(1, "/work/garden"), project(2, "/work/shore"));
    let places = [garden.clone(), shore.clone()];
    let mut studio = Studio::opened();
    studio.lists(&places);
    let first = studio.approves(&garden, &places);
    let second = studio.approves(&shore, &places);
    studio.refuses(second, "not_now", needs_a_permission());
    studio.refuses(first, "not_now", disk_is_full());
    studio.lists(&places);
    let said = studio.why_not_approved();
    assert_eq!(said.len(), 2, "{said:?}");
    assert_eq!(said[0].0, garden.path);
    assert!(said[0].1.contains(FULL), "{said:?}");
    assert_eq!(said[1].0, shore.path);
    assert!(said[1].1.contains("permission"), "{said:?}");
    // It says that nobody knows whether something was done.
    let doubts = studio.phone.page().row_troubles.iter();
    let doubts: Vec<bool> = doubts.map(|its| its.trouble.doubt.is_some()).collect();
    assert_eq!(doubts, [false, true]);
    assert_eq!(studio.why_not_approved_before(), NO_REASON);

    // Another folder stands at the place of the first one. The reason stays with the one that the person has approved.
    let places = [project(3, &garden.path), shore.clone()];
    studio.does(OnFolders::Look);
    studio.lists(&places);
    let rows = studio.why_not_approved();
    assert_eq!(rows, said[1..]);
    assert_eq!(studio.why_not_approved_before(), said[..1]);

    // Both are gone now. Each still has its own.
    studio.does(OnFolders::Look);
    studio.lists(&places[..1]);
    assert_eq!(studio.why_not_approved(), NO_REASON);
    assert_eq!(studio.why_not_approved_before(), said);

    // The next tap on a row takes away what the person has read, and a refusal without a reason brings none back.
    let tap = studio.approves(&places[0], &places);
    assert_eq!(studio.why_not_approved_before(), NO_REASON);
    studio.refuses(tap, "not_now", None);
    studio.lists(&places);
    let mut all = rows_of(&studio);
    assert_eq!(all.next(), Some(Some(Why::Refused)));
    assert_eq!(studio.why_not_approved(), NO_REASON);
}

fn rows_of(studio: &Studio) -> impl Iterator<Item = Option<Why>> {
    rows(studio.phone.page()).map(|(_, row)| row.why)
}

#[test]
fn a_reason_never_takes_the_place_of_a_sentence_that_says_more() {
    let garden = [project(1, "/work/garden")];
    for (code, why) in [
        ("operator_approval_stale", Why::Changed),
        ("root_replaced", Why::Changed),
        ("operator_declined", Why::Declined),
        ("operator_presence_unavailable", Why::NoCheck),
        ("operator_confirmation_busy", Why::NoCheck),
    ] {
        let mut studio = Studio::opened();
        studio.lists(&garden);
        let tap = studio.approves(&garden[0], &garden);
        studio.refuses(tap, code, disk_is_full());
        studio.lists(&garden);
        assert_eq!(rows_of(&studio).next(), Some(Some(why)), "{code}");
        assert_eq!(studio.why_not_approved(), NO_REASON, "{code}");
        // And without a row.
        studio.does(OnFolders::Look);
        studio.lists(&[]);
        let tapped = &studio.phone.page().its.tapped;
        assert_eq!(tapped[0].state, TappedState::Ended(why), "{code}");
        assert_eq!(studio.why_not_approved_before(), NO_REASON, "{code}");
    }
    for (end, why) in [
        (TapEnd::NotSent, Why::NotSent),
        (TapEnd::MayHaveRun, Why::NotConfirmed),
    ] {
        let mut studio = Studio::opened();
        studio.lists(&garden);
        let tap = studio.approves(&garden[0], &garden);
        studio.hears(Event::Tapped(tap, end));
        studio.lists(&garden);
        assert_eq!(rows_of(&studio).next(), Some(Some(why)));
        assert_eq!(studio.why_not_approved(), NO_REASON);
    }
}

/// The general sentence for a refusal stands there only as long as the computer has given no reason.
#[test]
fn the_app_says_that_a_list_was_refused_only_without_a_reason() {
    let garden = [project(1, "/work/garden")];
    let mut studio = Studio::opened();
    studio.lists(&garden);
    let texts = |studio: &Studio| {
        let words = studio.phone.page().words.clone();
        words.notes.iter().map(sentences::text).collect::<Vec<_>>()
    };
    assert_eq!(texts(&studio), [""; 0]);
    let words = studio.phone.page().words.clone();
    assert_eq!(sentences::text(&words.title), "Folder approvals");
    let state = words.rows[0].state.as_ref().map(sentences::text);
    assert_eq!(state.as_deref(), Some("Approve…"));

    studio.does(OnFolders::Look);
    studio.refuses_the_list(None);
    assert_eq!(texts(&studio), ["studio refused to show its folders."]);
    studio.does(OnFolders::Look);
    studio.refuses_the_list(disk_is_full());
    assert_eq!(texts(&studio), [""; 0]);
    assert!(studio.why_no_list().is_some());

    let mut its = Facts::clone(&studio.phone.facts);
    its.language = Language::German;
    studio.phone.learns(its);
    let german = sentences::text(&studio.phone.page().words.title);
    assert_ne!(german, "Folder approvals");
}
