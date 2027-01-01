//! What the person has said about themselves, in the toy world: one profile that all computers have.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::Arc;

use phone_all::{OnProfile, OpenProfile, Profile, ProfilePage};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, Computer, ComputerKey, Event, Facts, Feature, Found, Key, Now, Number, Order, Random,
    Told,
};
use phone_profile::{
    Change, Known, Line, Lines, Locked, Page, Place, ReplyLength, Scope, ScopeKind, Technical,
    Value as Shown,
};
use serde_json::{Map, Value, json};

use crate::by_hand::{Phone, computer, facts, later};

/// Every toy answer has the form of these samples.
const WHOLE: &str = include_str!("../../../phone-profile/fixtures/user-profile-v1.2/set-name.json");
const UNCHANGED: &str =
    include_str!("../../../phone-profile/fixtures/user-profile-v1.2/get-unchanged.json");
const LISTS: &str = include_str!("../../fixtures/projects-place-v1.16/list.json");

/// A zone that the computers don't know, as in the sample of its refusal.
const NO_ZONE: &str = "Future/Unlisted_City";

fn sample(text: &str) -> Value {
    let case: Value = serde_json::from_str(text).expect("it's JSON");
    let bytes = case["reply"]["reply_bytes"].as_str().expect("an answer");
    serde_json::from_str(bytes).expect("it's JSON")
}

/// How the saves of all lives have ended. A world in which something never happens proves nothing about it.
type Reached = Rc<RefCell<BTreeMap<String, usize>>>;

/// The person, and the computers with their workspaces and projects.
struct Computers {
    whole: Value,
    unchanged: Value,
    list: Value,
    user: Map<String, Value>,
    knows: BTreeMap<Scope, String>,
    /// Whether somebody only has worked there, without setting it up. The computer takes no line about it then.
    places: BTreeMap<ComputerKey, BTreeMap<Scope, bool>>,
    /// Every name that the person has ever had.
    names: BTreeSet<String>,
    /// The keys of the changes that have come.
    done: BTreeSet<String>,
    wrong: Option<String>,
    reached: Reached,
}

fn any_scope(dice: &mut Dice) -> Scope {
    let (kind, id) = match dice.below(3) {
        0 => (ScopeKind::Workspace, "wk-garden".to_owned()),
        _ => (ScopeKind::Project, format!("pj-{}", dice.below(4))),
    };
    let id = id.into();
    Scope { kind, id }
}

/// Another order than that of the ids.
fn name_of(scope: &Scope) -> String {
    let last = scope.id.bytes().last().unwrap_or_default();
    format!("Garden {}", 255 - last)
}

fn word(kind: ScopeKind) -> &'static str {
    match kind {
        ScopeKind::Workspace => "workspace",
        ScopeKind::Project => "project",
    }
}

impl Computers {
    fn new(dice: &mut Dice, reached: &Reached) -> Self {
        let lists: Value = serde_json::from_str(LISTS).expect("it's JSON");
        let mut computers = Self {
            whole: sample(WHOLE),
            unchanged: sample(UNCHANGED),
            list: lists[0]["reply"].clone(),
            user: Map::new(),
            knows: BTreeMap::new(),
            places: BTreeMap::new(),
            names: BTreeSet::new(),
            done: BTreeSet::new(),
            wrong: None,
            reached: reached.clone(),
        };
        for _ in 0..12 {
            computers.moves(dice);
        }
        computers
    }

    fn token(&self) -> String {
        let knows = self.knows.iter().map(|(scope, text)| (&scope.id, text));
        let knows: Vec<_> = knows.collect();
        format!("u1:{}", json!([self.user, knows]))
    }

    fn whole(&self) -> Said {
        let knows = self.knows.iter().map(|(scope, text)| {
            json!({ "scope": { "id": &*scope.id, "kind": word(scope.kind) }, "text": text })
        });
        let mut answer = self.whole.clone();
        let its = &mut answer["result"];
        its["expertise"] = json!(knows.collect::<Vec<_>>());
        its["user"] = json!(self.user);
        its["token"] = json!(self.token());
        Said::Body(answer.to_string().into())
    }

    fn lists(&self, computer: &ComputerKey) -> Said {
        let mut list = self.list.clone();
        let its = &mut list["result"];
        let (workspace, project) = (its["workspaces"][0].take(), its["projects"][0].take());
        let places = self.places.get(computer).into_iter().flatten();
        let (mut workspaces, mut projects) = (Vec::new(), Vec::new());
        for (scope, is_implicit) in places {
            let (all, mut entry, id) = match scope.kind {
                ScopeKind::Workspace => (&mut workspaces, workspace.clone(), "workspaceId"),
                ScopeKind::Project => (&mut projects, project.clone(), "projectId"),
            };
            entry[id] = json!(&*scope.id);
            entry["name"] = json!(name_of(scope));
            entry["implicit"] = json!(is_implicit);
            all.push(entry);
        }
        (its["workspaces"], its["projects"]) = (json!(workspaces), json!(projects));
        Said::Body(list.to_string().into())
    }

    fn sets(&mut self, field: &str, value: Value) {
        if let Some(name) = value.as_str().filter(|_| field == "name") {
            self.names.insert(name.to_owned());
        }
        match value {
            Value::Null => drop(self.user.remove(field)),
            value => drop(self.user.insert(field.to_owned(), value)),
        }
    }

    fn lines(&self) -> Lines {
        let text = |field: &str| {
            let text = self.user.get(field).and_then(Value::as_str);
            line(text.map(Arc::from))
        };
        let level = self.user.get("computer_savviness").and_then(Value::as_u64);
        let length = self.user.get("verbosity").and_then(Value::as_str);
        Lines {
            name: text("name"),
            called: text("address_as"),
            pronouns: text("pronouns"),
            technical: line(level.map(|level| match level {
                1 => Technical::Everyday,
                2 => Technical::ComputerSavvy,
                _ => Technical::Hacker,
            })),
            reply_length: line(length.map(|length| match length {
                "concise" => ReplyLength::Concise,
                "balanced" => ReplyLength::Balanced,
                _ => ReplyLength::Detailed,
            })),
            time_zone: text("time_zone"),
            known_in: self.knows.len(),
        }
    }

    /// The list "What you know", as these computers have it.
    fn known(&self, paired: &[&ComputerKey]) -> Known {
        let paired = || paired.iter().filter_map(|key| self.places.get(*key));
        let is_listed = |scope: &Scope| paired().any(|its| its.contains_key(scope));
        let takes_it = |scope: &Scope| paired().any(|its| its.get(scope) == Some(&false));
        let all = paired().flat_map(BTreeMap::keys);
        let all: BTreeSet<&Scope> = all
            .filter(|scope| takes_it(scope))
            .chain(self.knows.keys())
            .collect();
        let mut places: Vec<Place> = all
            .into_iter()
            .map(|scope| Place {
                scope: scope.clone(),
                name: is_listed(scope).then(|| name_of(scope).into()),
                text: line(self.knows.get(scope).map(|text| text.as_str().into())),
                locked: (!takes_it(scope)).then_some(Locked::NoneOfItsComputers),
            })
            .collect();
        places.sort_by_key(|its| {
            let name = its.name.as_ref().unwrap_or(&its.scope.id).to_lowercase();
            (its.scope.kind, name, its.scope.id.clone())
        });
        Known {
            places,
            ..nothing_known()
        }
    }
}

/// A list without a place, in which nothing is missing.
fn nothing_known() -> Known {
    Known {
        places: Vec::new(),
        is_reading: false,
        not_read: Vec::new(),
        away: Vec::new(),
    }
}

/// The level as the whole app hears it.
fn level_of(level: Technical) -> phone_feature::Technical {
    match level {
        Technical::Everyday => phone_feature::Technical::Everyday,
        Technical::ComputerSavvy => phone_feature::Technical::ComputerSavvy,
        Technical::Hacker => phone_feature::Technical::Hacker,
    }
}

fn line<T>(value: Option<T>) -> Line<T> {
    Line {
        value: value.map_or(Shown::NotSet, |value| Shown::Is { value }),
        is_saving: false,
    }
}

impl Toy for Computers {
    type Feature = Profile;

    fn opens(&mut self, _: &Facts, dice: &mut Dice) -> Option<OpenProfile> {
        // They mostly stay on the page that they have.
        let shows_known = dice.once_in(2);
        dice.once_in(3).then_some(OpenProfile { shows_known })
    }

    fn does(&mut self, page: &ProfilePage, dice: &mut Dice) -> Option<OnProfile> {
        if dice.once_in(4) {
            return Some(OnProfile::ShowsKnown(page.known.is_none()));
        }
        let text = match dice.below(6) {
            0 => String::new(),
            // Too long for each line, so it never leaves.
            1 => "long ".repeat(80),
            number => format!("words {number}"),
        };
        Some(OnProfile::Save(match dice.below(10) {
            0 => Change::Name(text),
            1 => Change::Called(text),
            2 => Change::Pronouns(text),
            3 => {
                let levels = [Technical::Everyday, Technical::Hacker];
                Change::Technical(levels[dice.below(2)])
            }
            4 => {
                let lengths = [ReplyLength::Concise, ReplyLength::Detailed];
                Change::ReplyLength(lengths[dice.below(2)])
            }
            5 => {
                let zones = [None, Some("Europe/Berlin"), Some(NO_ZONE)];
                Change::TimeZone(zones[dice.below(3)].map(Into::into))
            }
            _ => Change::Knows(any_scope(dice), text),
        }))
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        match call.operation {
            "enumerate" => self.lists(computer),
            _ if params["token"] == json!(self.token()) => {
                let mut answer = self.unchanged.clone();
                answer["result"]["token"] = params["token"].clone();
                Said::Body(answer.to_string().into())
            }
            _ => self.whole(),
        }
    }

    fn frame(&mut self, _: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        None
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let mut params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let key = params["request_key"].as_str().expect("it has a key");
        if !self.done.insert(key.to_owned()) {
            self.wrong = Some("a change has come twice".to_owned());
        }
        let value = params["value"].take();
        if value.as_str().is_some_and(|text| text.len() > 300) {
            self.wrong = Some("a text is too long, and it has left".to_owned());
        }
        match params["field"].as_str().expect("it names a line") {
            "time_zone" if value == NO_ZONE => return Said::Refused("invalid_value"),
            "expertise" => {
                let scope = &params["scope"];
                let is_workspace = scope["kind"] == "workspace";
                let scope = Scope {
                    kind: match is_workspace {
                        true => ScopeKind::Workspace,
                        false => ScopeKind::Project,
                    },
                    id: scope["id"].as_str().expect("it has an id").into(),
                };
                let its = self.places.get(computer);
                if its.and_then(|its| its.get(&scope)) != Some(&false) {
                    return Said::Refused("unknown_scope");
                }
                match value.as_str() {
                    Some(text) => drop(self.knows.insert(scope, text.to_owned())),
                    None => drop(self.knows.remove(&scope)),
                }
            }
            field => {
                let field = field.to_owned();
                self.sets(&field, value);
            }
        }
        self.whole()
    }

    /// Another device changes a line, or a computer gets another project.
    fn moves(&mut self, dice: &mut Dice) {
        let text = format!("other words {}", dice.below(3));
        match dice.below(7) {
            0 => self.sets("name", json!(text)),
            1 => self.sets("name", Value::Null),
            2 => self.sets("computer_savviness", json!(dice.below(3) + 1)),
            3 => drop(self.knows.insert(any_scope(dice), text)),
            4 => self.sets("time_zone", json!("US/Pacific")),
            _ => {
                let computer = format!("{:064x}", dice.below(3) + 1);
                let its = self.places.entry(computer.as_str().into()).or_default();
                let scope = any_scope(dice);
                let is_implicit = scope.kind == ScopeKind::Project && dice.once_in(4);
                match dice.once_in(2) {
                    true => its.remove(&scope),
                    false => its.insert(scope, is_implicit),
                };
            }
        }
    }

    /// The profile is read for the whole app, too.
    fn works_alone(&self) -> bool {
        true
    }

    fn holds(&self, page: Option<&ProfilePage>, facts: &Facts) -> Result<(), String> {
        if let Some(wrong) = &self.wrong {
            return Err(wrong.clone());
        }
        let saved = page.and_then(|page| page.its.saved.as_ref());
        let mut reached = self.reached.borrow_mut();
        if let Some(saved) = saved {
            *reached.entry(format!("{:?}", saved.end)).or_default() += 1;
        }
        let lines = page.and_then(|page| page.its.lines.as_ref());
        if facts.computers.is_empty() && lines.is_some() {
            return Err("no computer is paired, and the phone knows the person".to_owned());
        }
        match lines.map(|lines| &lines.name) {
            Some(Line {
                value: Shown::Is { value: name },
                is_saving: false,
            }) if !self.names.contains(&**name) => Err(format!("nobody has said {name}")),
            _ => Ok(()),
        }
    }

    fn is_right(&self, _: &OpenProfile, page: &ProfilePage, facts: &Facts) -> Result<(), String> {
        let paired: Vec<&ComputerKey> = facts.computers.iter().map(|its| &its.key).collect();
        let is_alone = paired.is_empty();
        let expected = Page {
            lines: (!is_alone).then(|| self.lines()),
            locked: is_alone.then_some(Locked::NoComputer),
            saving: None,
            // What became of the last save stands there until the next one.
            saved: page.its.saved.clone(),
            not_read: Vec::new(),
        };
        if *page.its != expected {
            return Err(format!("{:?} isn't {expected:?}", page.its));
        }
        let technical = expected.lines.as_ref().map(|lines| &lines.technical.value);
        let level = match technical {
            Some(Shown::Is { value: level }) => Some(level_of(*level)),
            _ => None,
        };
        if facts.told.technical != level {
            return Err(format!("the app was told {:?}, not {level:?}", facts.told));
        }
        let Some(known) = &page.known else {
            return Ok(());
        };
        let expected = match is_alone {
            true => nothing_known(),
            false => self.known(&paired),
        };
        match **known == expected {
            true => Ok(()),
            false => Err(format!("{known:?} isn't {expected:?}")),
        }
    }
}

#[test]
fn the_profile_keeps_every_promise() {
    run(|dice| Computers::new(dice, &Reached::default()), 0..1_000);
}

/// Sessions with everything offered are rare in the toy world, so it takes many lives until each of these has happened. A world in which
/// something never happens proves nothing about it.
#[test]
#[ignore = "it takes minutes"]
fn the_profile_does_so_in_many_lives() {
    let reached = Reached::default();
    run(|dice| Computers::new(dice, &reached), 0..200_000);
    let reached = reached.borrow();
    let expected = [
        "Done",
        "Problem(TooLong { most: 64 })",
        "UnknownTimeZone",
        "PlaceGone",
        "NotSaved",
        "NotConfirmed",
    ];
    let never: Vec<_> = expected
        .iter()
        .filter(|its| !reached.contains_key(**its))
        .collect();
    assert!(never.is_empty(), "never seen: {never:?} in {reached:?}");
}

/// The last computer was unpaired while the app wasn't there. Nobody opens the page then, and the words of the person go all the same.
#[test]
fn what_was_kept_goes_when_no_computer_is_paired_any_more() {
    let mut rules = phone_profile::Profile::new(None);
    let session = phone_profile::Session {
        number: 1,
        reads: true,
        saves: true,
        lists: true,
    };
    let studio = phone_profile::Computer {
        key: "studio".into(),
        session: Some(session),
    };
    let _ = rules.handle(phone_profile::Event::Computers(vec![studio]));
    let asks = rules.handle(phone_profile::Event::Look);
    let [phone_profile::Order::Ask { id, .. }] = asks[..] else {
        panic!("one question");
    };
    let answer = sample(WHOLE).to_string();
    let came = phone_profile::Came::Answer(answer.as_bytes());
    let keeps = rules.handle(phone_profile::Event::Heard(id, came));
    let [phone_profile::Order::Keep(Some(kept))] = &keeps[..] else {
        panic!("it's kept");
    };

    let mut profile = Profile::new(Random::system());
    let (facts, now) = (Arc::<Facts>::default(), Now { steady: 1, real: 1 });
    let orders = profile.hears(Event::Facts, &facts, now);
    let [Order::Find(key)] = &orders[..] else {
        panic!("it looks for what was kept, and does nothing before it has come: {orders:?}");
    };
    let orders = profile.hears(
        Event::Found(key.clone(), Found::Value(kept.clone())),
        &facts,
        now,
    );
    let gone = Order::Keep {
        key: key.clone(),
        about: None,
        value: None,
    };
    assert_eq!(orders, [gone]);
}

type Orders = Vec<Order<OpenProfile, ProfilePage>>;

/// The only question among these, and nothing else is asked.
fn the_question(orders: &Orders) -> (Number, &'static str) {
    let asks = orders.iter().filter_map(|order| match order {
        Order::Ask { number, call, .. } => Some((*number, call.operation)),
        _ => None,
    });
    let asks: Vec<_> = asks.collect();
    match asks[..] {
        [ask] => ask,
        _ => panic!("one question, and not {orders:?}"),
    }
}

/// What the whole app shows depends on it. So it's read at the start, but no more than that: nobody looks at the page.
#[test]
fn the_level_is_read_without_the_page_once_at_the_start_and_again_after_an_hour() {
    let answer = |level: u64| {
        let mut answer = sample(WHOLE);
        answer["result"]["user"]["computer_savviness"] = json!(level);
        answer["result"]["token"] = json!(format!("u1:{level}"));
        Ok(answer.to_string().into_bytes())
    };
    let tells = |level| Order::Tells(Told::Technical(Some(level)));
    let is_in = |orders: &Orders, level| orders.contains(&tells(level));
    let studio = computer(1, "studio", Some(5));
    let here = facts(&[studio.clone(), computer(2, "attic", Some(6))]);
    let here = Facts {
        on_top: None,
        ..here
    };
    let away = Facts {
        in_front: false,
        ..here.clone()
    };
    // The phone was opened by an alert, and nobody looks at the app yet.
    let mut phone = Phone::new(Profile::new(Random::system()), away.clone());
    let orders = phone.hears(Event::Found(Key::passing("profile"), Found::Nothing));
    assert_eq!(orders, []);
    let (number, operation) = the_question(&phone.learns(here.clone()));
    assert_eq!(operation, "user.get");
    let orders = phone.hears(Event::Answered(number, answer(1)));
    assert!(
        is_in(&orders, phone_feature::Technical::Everyday),
        "{orders:?}"
    );

    // The person leaves the app and comes back within the hour, and a computer gets a new session.
    phone.now = later(3_000_000);
    assert_eq!(phone.learns(away.clone()), []);
    assert_eq!(phone.learns(here.clone()), []);
    let anew = Computer {
        session: Some(7),
        ..studio
    };
    let anew = Facts {
        computers: Arc::new([anew]),
        ..here.clone()
    };
    assert_eq!(phone.learns(anew), []);
    assert_eq!(phone.learns(away.clone()), []);
    phone.now = later(3_600_001);
    let (number, _) = the_question(&phone.learns(here.clone()));
    let orders = phone.hears(Event::Answered(number, answer(3)));
    assert!(
        is_in(&orders, phone_feature::Technical::Hacker),
        "{orders:?}"
    );

    // Its last computer is unpaired. What was known about the person goes, for the whole app as well.
    let nobody = Facts {
        computers: Arc::new([]),
        ..here
    };
    let orders = phone.learns(nobody);
    assert!(orders.contains(&Order::Tells(Told::Technical(None))));
}
