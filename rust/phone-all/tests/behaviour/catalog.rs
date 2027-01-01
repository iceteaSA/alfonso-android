//! The catalog and the sheet of an installation in the toy world, with the answers that were recorded.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::{Arc, LazyLock, Mutex};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use phone_all::{Catalog, CatalogPage, Drawn, OnCatalog, OpenCatalog, PackagePage};
use phone_catalog::{
    Button, Chosen, Filter, Kind, NoButton, PackageId, Seen, State as Stands, Used, View,
};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, Change, Computer, ComputerId, ComputerKey, Event, Facts, Failure, Feature, Fetched,
    Fonso, Key, Lane, Millis, Now, Number, Offers, Order, Place, Portrait, PortraitSize, Random,
    Sentence, SignEnd, SigningHere, Tap, TapEnd, Whose,
};
use phone_install::phone_signed::PublicKey;
use phone_install::{
    Asked, End, Failure as NoReview, Here, Line, NoYes, PackageKind, Page as Sheet, Signer, State,
    TextContent, TextState, TicksAllow, What,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::by_hand::{Phone, computer, facts, fonso, key, later};
use crate::records;

const INSTALLED: &str = "catalog.installed";
const WATCH: &str = "catalog.installed_watch";
const SWITCH: &str = "catalog.auto_updates_set";
const PREPARE: &str = "catalog.review_prepare";
const GET: &str = "catalog.review_get";
const STATUS: &str = "catalog.review_status";
const SOURCE: &str = "catalog.review_source";
const COMPARE: &str = "catalog.review_compare";
const APPLY: &str = "catalog.review_apply_checked";
const PICKED: &str = "catalog.review_picked_grants";

/// The group of computers that share the switch, as it was recorded.
const FLEET: &str = "0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f";

const ICON: &[u8] = include_bytes!("../../fixtures/catalog-browse-icon-v1/icon.png");
const OTHER_ICON: &[u8] =
    include_bytes!("../../fixtures/catalog-browse-icon-v1/icon-wrong-bytes.png");

macro_rules! catalog_sample {
    ($name:literal) => {
        read(include_str!(concat!("../../fixtures/", $name)))
    };
}

macro_rules! review_sample {
    ($name:literal) => {
        read(include_str!(concat!(
            "../../fixtures/catalog-review-v2.20/",
            $name
        )))
    };
}

fn read(text: &str) -> Value {
    serde_json::from_str(text).expect("a sample is JSON")
}

/// The recorded answer to this case, without its envelope.
fn answer_of(sample: &Value, case: &str) -> Value {
    let cases = sample.as_array().expect("a list of cases");
    let its = cases.iter().find(|its| its["case"] == case);
    let its = its.expect("there is such a case");
    let mut answer = match its["reply_bytes"].as_str() {
        Some(bytes) => read(bytes),
        None => its["reply"].clone(),
    };
    answer["result"].take()
}

fn sha(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The four packages that a computer can be asked for a review of.
const SKILL: usize = 0;
const FLOW: usize = 1;
const PLUGIN: usize = 2;
const PERSONA: usize = 3;

/// The reviews, with what each of them is about.
static REVIEWS: LazyLock<[Value; 4]> = LazyLock::new(|| {
    [
        answer_of(&review_sample!("plain-skill.json"), "phone-prepare-skill"),
        answer_of(&review_sample!("sections.json"), "phone-install-with-picks"),
        answer_of(
            &review_sample!("plugin-update-picks-preselected.json"),
            "phone-plugin-update-picks-preselected-one_of_three-prepare",
        ),
        answer_of(&review_sample!("approve-here.json"), "phone-prepare"),
    ]
});

/// A row of an installed package.
static HELD: LazyLock<Value> = LazyLock::new(|| {
    let sample = catalog_sample!("catalog-installed-v1.11/update-available.json");
    answer_of(&sample, "verified-updates")["packages"][0].take()
});

static FRAME: LazyLock<Value> = LazyLock::new(|| {
    let mut sample = catalog_sample!("catalog-installed-v1.11/watch.json");
    sample[0]["frames"][0]["body"].take()
});

/// How the switch stands after a change, in a group of computers.
static SETTING: LazyLock<Value> = LazyLock::new(|| {
    let sample = catalog_sample!("catalog-auto-updates-v1.1/switch.json");
    answer_of(&sample, "phone-fleet-set-on")
});

/// The rows of the public list. The first two were recorded, one of them with its picture. The catalog has something else in the place
/// of the picture of the plugin. The persona isn't listed.
static LISTED: LazyLock<Vec<Value>> = LazyLock::new(|| {
    let sample = catalog_sample!("catalog-browse-icon-v1/browse-icon.json");
    let page = read(sample["complete"]["body"].as_str().expect("a body"));
    let mut rows = page["packages"].as_array().expect("rows").clone();
    for (package, version) in [(SKILL, "1.0.0"), (FLOW, "1.0.0"), (PLUGIN, "2.0.0")] {
        let mut row = rows[1].clone();
        let subject = &REVIEWS[package]["subject"];
        row["name"] = subject["name"].clone();
        row["kind"] = subject["kind"].clone();
        row["latest_version"] = json!(version);
        row["summary"] = subject["summary"].clone();
        row["title"] = json!(["Hello", "Tidy the board", "Linear"][package]);
        if package == PLUGIN {
            row["icon"] = json!({ "sha256": wrong_picture() });
        }
        rows.push(row);
    }
    rows
});

fn wrong_picture() -> String {
    "ab".repeat(32)
}

fn id_of(row: &Value) -> PackageId {
    let text = |name: &str| row[name].as_str().expect("a text").into();
    PackageId {
        kind: text("kind"),
        name: text("name"),
    }
}

fn id(package: usize) -> PackageId {
    id_of(&REVIEWS[package]["subject"])
}

/// The program of the flow, a bit longer than a piece of it.
fn program(release: u32) -> String {
    format!("release({release});\n").repeat(1_500)
}

/// A review that a computer has made.
#[derive(Clone)]
struct Made {
    package: usize,
    release: u32,
    body: Value,
    ends: Millis,
    replaced_by: Option<String>,
}

/// What became of a request, with everything that it named.
struct Attempt {
    params: Value,
    /// The code of the refusal, or that it's done.
    refused: Option<&'static str>,
}

/// One computer, without what all of them share.
#[derive(Default)]
struct Its {
    /// The persona is approved there.
    has_approved: bool,
    made: BTreeMap<String, Made>,
    attempts: BTreeMap<String, Attempt>,
}

/// What the page was told since the core has begun.
#[derive(Clone, Default)]
struct Told {
    view: View,
    package: Option<PackageId>,
    in_sight: Vec<PackageId>,
}

/// The key of the phone.
fn approval_key() -> records::Phone {
    records::Phone::new(7)
}

fn signer() -> SigningHere {
    static SIGNER: LazyLock<Signer> = LazyLock::new(|| Signer {
        key: PublicKey::new(&approval_key().public()).expect("a key"),
        pairing: None,
        session: None,
    });
    SigningHere::Ready(Box::new(SIGNER.clone()))
}

/// The id of the machine of the toy computer with this number.
fn machine(number: u32) -> String {
    format!("{number:032x}")
}

/// Whoever is ticked in this review may use its plugin on two computers. That's a promise, and what it leads to is in [`behind`].
fn promises(review: &mut Value, now: Now) {
    let number = review["review_id"].clone();
    let section = &mut review["picks"]["sections"][0];
    let options = section["options"].as_array().expect("options").iter();
    let records = options.map(|option| {
        let fonso = option["id"].as_str().expect("an id");
        let name = sha(format!("{number} {fonso}").as_bytes());
        json!({
            "grant_id": name[..32],
            "holders": {fonso: {"holder": {"kind": "agent", "agent_id": fonso}}},
        })
    });
    let records: Vec<Value> = records.collect();
    section["grant"] = json!({
        "issuer": "plexus", "fleet_id": records::FLEET, "computers": [machine(1), machine(2)],
        "issued_at_ms": now.real, "deliver_until_ms": now.real + 600_000, "expires_at_ms": null,
        "access": [{
            "subject": {"kind": "package", "id": section["package"]},
            "actions": [{"id": "read", "label": "Read issues", "effect": "read", "definition_digest": sha(b"read")}],
        }],
        "records": records,
    });
}

/// The id, the record and the rows of each permission behind these ticks.
fn behind(review: &Value, chosen: &Value) -> Vec<cingulate_grant::PickedRecord> {
    let section = &review["picks"]["sections"][0];
    let Some(grant) = section.get("grant") else {
        return Vec::new();
    };
    let key = section["key"].as_str().expect("a key");
    let ticked: Vec<String> = serde_json::from_value(chosen[key].clone()).expect("ids");
    cingulate_grant::picked(grant, &ticked).expect("a good promise")
}

fn answer_for_ticks(review: &Value, chosen: &Value) -> Value {
    let section = &review["picks"]["sections"][0]["key"];
    let grants = behind(review, chosen).into_iter().map(|its| {
        json!({
            "section": section, "grant_id": its.grant_id, "record_b64url": records::encode(&its.record),
            "payload_b64url": records::encode(&its.payload), "signing": "check",
        })
    });
    json!({
        "grants": grants.collect::<Vec<_>>(), "review_id": review["review_id"],
        "review_digest": review["review_digest"], "selections": chosen, "signatureList": true,
    })
}

/// Whether a request has exactly the permissions behind its ticks, each with a signature of this phone that counts now.
fn is_signed(review: &Value, params: &Value, now: Now) -> bool {
    let sent = params["grant_containers"].as_array();
    let sent = sent.map_or(&[][..], Vec::as_slice);
    let containers: Vec<&Value> = sent.iter().map(|its| &its["container_b64url"]).collect();
    let all = json!({ "containers_b64url": containers }).to_string();
    let trusts = records::Trusts(approval_key().public());
    let taken = records::taken(&all, &trusts, &machine(1), now.real);
    let behind = behind(review, &params["selections"]);
    let payloads = behind
        .iter()
        .map(|its| read(std::str::from_utf8(&its.payload).expect("a text")));
    let sent = containers
        .iter()
        .map(|container| records::payload_of(container.as_str().expect("a text")));
    taken.is_ok() && sent.eq(payloads)
}

/// How often each thing has happened, in all lives of the toy world together.
type Reached = Rc<RefCell<BTreeMap<String, usize>>>;

/// The computers share what is chosen and the switch, as those of one person do.
struct Computers {
    now: Now,
    there: BTreeMap<ComputerKey, Its>,
    /// The chosen version of each package.
    chosen: [Option<&'static str>; 4],
    /// Who uses the persona.
    users: Vec<String>,
    /// How often each package was published anew. A review of an older one doesn't hold any more.
    releases: [u32; 4],
    is_on: bool,
    position: i64,
    has_fleet: bool,
    /// Rises with each change, for the watches.
    seq: u64,
    last_review: u32,
    requests: usize,
    switches: usize,
    /// The number and the digest of each review that somebody has said yes to, and how often.
    yeses: Vec<(String, String)>,
    /// The packages that some computer has installed or approved because of a request.
    done: BTreeSet<PackageId>,
    /// The requests of which a computer has said that it has never heard of them.
    never_heard_of: BTreeSet<String>,
    opened: Option<OpenCatalog>,
    told: RefCell<Told>,
    wrong: Wrong,
    reached: Reached,
}

fn agents(dice: &mut Dice) -> Vec<String> {
    let all = (0..4).filter(|_| dice.once_in(2));
    all.map(|at| format!("fonso-{at}")).collect()
}

fn refuses(code: &'static str, detail: &Value) -> Said {
    Said::RefusedWith {
        code,
        detail: Some(detail.to_string().into()),
        message: None,
    }
}

fn says(answer: &Value) -> Said {
    Said::Body(json!({ "result": answer }).to_string().into())
}

fn done() -> Said {
    says(&json!({"state": "applied", "generation": 3, "pin_digest": "ab".repeat(32)}))
}

impl Computers {
    fn new(dice: &mut Dice, reached: &Reached) -> Self {
        let there = (1..=3).map(|number| (key(number), Its::default()));
        Self {
            now: Now { steady: 0, real: 0 },
            there: there.collect(),
            chosen: [None, None, Some("1.0.0"), Some("1.0.0")],
            users: agents(dice),
            releases: [0; 4],
            is_on: false,
            position: 0,
            has_fleet: !dice.once_in(5),
            seq: 0,
            last_review: 0,
            requests: dice.below(35),
            switches: dice.below(20),
            yeses: Vec::new(),
            done: BTreeSet::new(),
            never_heard_of: BTreeSet::new(),
            opened: None,
            told: RefCell::default(),
            wrong: Wrong::default(),
            reached: reached.clone(),
        }
    }

    fn reaches(&self, what: impl Into<String>) {
        *self.reached.borrow_mut().entry(what.into()).or_default() += 1;
    }

    fn setting(&self) -> Value {
        let mut setting = SETTING.clone();
        let members = setting.as_object_mut().expect("it has members");
        members.insert("on".to_owned(), json!(self.is_on));
        members.insert("log_position".to_owned(), json!(self.position));
        if self.position == 0 {
            members.remove("changed_at_ms");
            members.remove("changed_on");
        }
        if !self.has_fleet {
            members.remove("fleet");
        }
        setting
    }

    fn installed(&self, computer: &ComputerKey) -> Value {
        let rows = self.chosen.iter().enumerate();
        let rows = rows.filter_map(|(package, version)| {
            let version = (*version)?;
            let mut row = HELD.clone();
            let id = id(package);
            row["kind"] = json!(&*id.kind);
            row["name"] = json!(&*id.name);
            row["version"] = json!(version);
            row["here"] = json!("active");
            row["publisher"] = REVIEWS[package]["packages"][0]["publisher"].clone();
            if (package, version) != (PLUGIN, "1.0.0") {
                row.as_object_mut().expect("a row").remove("update");
            }
            if package == PERSONA {
                row["used_by"]["agents"] = json!(self.users);
                if !self.there[computer].has_approved {
                    row["approval_here"] = json!("needed");
                }
            }
            Some(row)
        });
        json!({
            "packages": rows.collect::<Vec<_>>(), "auto_updates": self.setting(),
            "updates": {"checked_at_ms": 700, "complete": true},
        })
    }

    fn makes(&mut self, computer: &ComputerKey, package: usize) -> String {
        self.last_review += 1;
        let number = format!("review-{}", self.last_review);
        let release = self.releases[package];
        let mut body = REVIEWS[package].clone();
        body["packages"][0]["summary"] = json!(format!("release {release}"));
        if let Some(source) = body.pointer_mut("/sources/0") {
            let program = program(release);
            let is_its = |source: &mut Value| {
                source["bytes"] = json!(program.len());
                source["sha256"] = json!(sha(program.as_bytes()));
            };
            is_its(source);
            is_its(&mut body["sections"][0]["facts"][0]["flow"]["source"]);
        }
        body["review_digest"] = json!(sha(format!("{package} {release}").as_bytes()));
        body["review_id"] = json!(number);
        let ends = self.now.real + 600_000;
        body["expires_at_ms"] = json!(ends);
        // The first computer is from before there was such a thing.
        if package == PLUGIN && *computer != key(1) {
            promises(&mut body, self.now);
        }
        let made = Made {
            package,
            release,
            body,
            ends,
            replaced_by: None,
        };
        self.its(computer).made.insert(number.clone(), made);
        number
    }

    fn its(&mut self, computer: &ComputerKey) -> &mut Its {
        self.there.get_mut(computer).expect("one of the three")
    }

    /// Why nothing can be done with this review any more.
    fn is_over(&self, computer: &ComputerKey, review: &str) -> Option<(&'static str, Value)> {
        let Some(made) = self.there[computer].made.get(review) else {
            return Some(("review_unknown", Value::Null));
        };
        if let Some(next) = &made.replaced_by {
            return Some(("review_replaced", json!({ "review_id": next })));
        }
        (self.now.real >= made.ends).then_some(("review_expired", Value::Null))
    }

    fn prepares(&mut self, computer: &ComputerKey, params: &Value) -> Said {
        let replaces = params["replaces"].as_str();
        if let Some((code, detail)) = replaces.and_then(|old| self.is_over(computer, old)) {
            return refuses(code, &detail);
        }
        let mut reviews = REVIEWS.iter();
        let package = reviews.position(|its| its["change"] == params["change"]);
        let package = package.expect("one that the page can ask for");
        if package == PERSONA && self.there[computer].has_approved {
            return Said::Refused("approval_not_needed");
        }
        let new = self.makes(computer, package);
        let its = self.its(computer);
        if let Some(old) = replaces.and_then(|old| its.made.get_mut(old)) {
            old.replaced_by = Some(new.clone());
        }
        says(&its.made[&new].body)
    }

    fn source(&self, computer: &ComputerKey, review: &str, params: &Value) -> Said {
        let made = &self.there[computer].made[review];
        if made.release != self.releases[made.package] {
            return Said::Refused("source_mismatch");
        }
        let program = program(made.release);
        let start = params["offset"].as_u64().expect("a number");
        let start = usize::try_from(start).expect("a small one");
        let end = (start + 16_384).min(program.len());
        says(&json!({
            "bytes": STANDARD.encode(&program[start..end]), "expires_at_ms": made.ends,
            "language": made.body["sources"][0]["language"], "offset": start,
            "sha256": sha(program.as_bytes()), "total": program.len(),
        }))
    }

    fn applies(&mut self, computer: &ComputerKey, params: Value) -> Said {
        let text = |name: &str| params[name].as_str().expect("a text").to_owned();
        let (name, review, digest) = (
            text("request_key"),
            text("review_id"),
            text("review_digest"),
        );
        if let Some(attempt) = self.there[computer].attempts.get(&name) {
            assert_eq!(attempt.params, params, "the same name for another request");
            return attempt.refused.map_or_else(done, Said::Refused);
        }
        assert!(
            self.yeses.contains(&(review.clone(), digest.clone())),
            "nobody has said yes to {review}"
        );
        if self.never_heard_of.remove(&name) {
            self.reaches("the same request again");
        }
        self.requests += 1;
        if self.requests.is_multiple_of(7) {
            // Something of it was published anew in the last moment.
            self.releases = self.releases.map(|release| release + 1);
        }
        let made = self.there[computer].made.get(&review).cloned();
        let (code, detail) = match (self.is_over(computer, &review), made) {
            (Some((code, detail)), _) => (Some(code), detail),
            (None, None) => (Some("review_unknown"), Value::Null),
            (None, Some(made)) => {
                assert_eq!(made.body["review_digest"], json!(digest));
                if made.release != self.releases[made.package] {
                    let new = self.makes(computer, made.package);
                    let its = self.its(computer);
                    let body = its.made[&new].body.clone();
                    let old = its.made.get_mut(&review).expect("it's there");
                    old.replaced_by = Some(new);
                    (Some("review_changed"), body)
                } else if self.requests.is_multiple_of(5) {
                    (Some("operator_declined"), Value::Null)
                } else if made.package == PLUGIN && self.requests.is_multiple_of(4) {
                    (Some("grant_containers_mismatch"), Value::Null)
                } else {
                    // Nothing leaves without the signature that its ticks need, and none that is over.
                    assert!(is_signed(&made.body, &params, self.now), "{params}");
                    if params.get("grant_containers").is_some() {
                        self.reaches("signed permissions");
                    }
                    self.installs(computer, made.package);
                    (None, Value::Null)
                }
            }
        };
        self.reaches(code.unwrap_or("applied"));
        let attempt = Attempt {
            params,
            refused: code,
        };
        self.its(computer).attempts.insert(name, attempt);
        code.map_or_else(done, |code| refuses(code, &detail))
    }

    fn installs(&mut self, computer: &ComputerKey, package: usize) {
        self.seq += 1;
        self.done.insert(id(package));
        self.reaches(format!("package {package} is done"));
        match package {
            PERSONA => self.its(computer).has_approved = true,
            PLUGIN => self.chosen[package] = Some("2.0.0"),
            _ => self.chosen[package] = Some("1.0.0"),
        }
    }

    fn switches(&mut self, params: &Value) -> Said {
        self.switches += 1;
        if self.switches.is_multiple_of(5) {
            // Somebody at a computer was quicker.
            (self.is_on, self.position, self.seq) = (!self.is_on, self.position + 1, self.seq + 1);
        }
        let its = params["expect_log_position"].as_i64();
        let fleet = params.get("expect_fleet").map(|fleet| fleet.as_str());
        assert_eq!(fleet, self.has_fleet.then_some(Some(FLEET)));
        assert_eq!(params["request_key"].as_str().map(str::len), Some(32));
        if its != Some(self.position) {
            self.reaches("switch setting_changed");
            return refuses("setting_changed", &self.setting());
        }
        if self.switches.is_multiple_of(4) {
            return Said::Refused("operator_declined");
        }
        self.reaches("switched");
        self.is_on = params["on"].as_bool().expect("on or off");
        self.position += 1;
        self.seq += 1;
        says(&self.setting())
    }

    /// The ids of the rows that this view has to have, in their order.
    fn rows(&self, view: &View, is_anybody_there: bool) -> Vec<PackageId> {
        let persona = json!({
            "kind": &*id(PERSONA).kind, "name": &*id(PERSONA).name, "title": "", "summary": "",
        });
        let rows = LISTED.iter().chain(is_anybody_there.then_some(&persona));
        let rows = rows.filter(|row| {
            let id = id_of(row);
            let all =
                ["name", "title", "summary"].map(|name| row[name].as_str().unwrap_or_default());
            let is_kind = match view.filter {
                Filter::All => true,
                Filter::Skills => id.kind() == Kind::Skill,
                Filter::Flows => id.kind() == Kind::Flow,
                other => panic!("nobody filters by {other:?}"),
            };
            is_kind && all.join("\n").to_lowercase().contains(&view.search)
        });
        rows.map(id_of).collect()
    }

    /// How a package stands on a computer.
    fn stands(
        &self,
        computer: &ComputerKey,
        package: &PackageId,
    ) -> (Stands, Option<&'static str>) {
        let at = (0..4).find(|at| id(*at) == *package);
        match at.and_then(|at| Some((at, self.chosen[at]?))) {
            None => (Stands::NotInstalled, None),
            Some((PERSONA, version)) if !self.there[computer].has_approved => {
                (Stands::NeedsApproval, Some(version))
            }
            Some((_, version)) => (Stands::Ready { is_going: false }, Some(version)),
        }
    }

    fn list_is_right(&self, page: &CatalogPage, facts: &Facts) -> Result<(), String> {
        let told = self.told.borrow();
        let list = &page.list;
        // The page says that the public list couldn't be read as a whole, and has a button for that.
        if list.public.trouble.is_some() {
            return Ok(());
        }
        if list.public.is_reading || list.public.is_partial || !list.notes.is_empty() {
            return Err(format!(
                "it's still {:?} with {:?}",
                list.public, list.notes
            ));
        }
        let is_anybody_there = !facts.computers.is_empty();
        let expected = self.rows(&told.view, is_anybody_there);
        let shown: Vec<PackageId> = list.rows.iter().map(|row| row.id.clone()).collect();
        if shown != expected {
            return Err(format!("{:?} has {shown:?}, not {expected:?}", told.view));
        }
        for row in &list.rows {
            let fonsos = self.users.len();
            let at = (0..4).find(|at| id(*at) == row.id && is_anybody_there);
            let is_right = match (&row.used, at.and_then(|at| Some((at, self.chosen[at]?)))) {
                (Used::NotInstalled, None) => true,
                (Used::ByNobody, Some((at, _))) => at != PERSONA || fonsos == 0,
                (
                    Used::By {
                        fonsos: its,
                        is_all,
                        ..
                    },
                    Some((PERSONA, _)),
                ) => *is_all && usize::try_from(*its) == Ok(fonsos),
                _ => false,
            };
            let update = at == Some(PLUGIN) && self.chosen[PLUGIN] == Some("1.0.0");
            if !is_right || row.update != update {
                return Err(format!("it isn't so: {row:?}"));
            }
        }
        self.reaches("a whole list");
        self.pictures_are_right(page, &told)
    }

    /// Every row in sight that has a picture has it on the page, except for the one with something else in its place.
    fn pictures_are_right(&self, page: &CatalogPage, told: &Told) -> Result<(), String> {
        let rows = page.list.rows.iter();
        let mut seen: Vec<_> = rows.filter(|row| told.in_sight.contains(&row.id)).collect();
        let package = page.package.as_ref().and_then(|its| its.its.as_ref());
        seen.extend(package.map(|package| &package.row));
        let is_there = seen
            .iter()
            .any(|row| row.picture.as_deref() == Some(&*sha(ICON)));
        let shown: Vec<&[u8]> = page.pictures.iter().map(|its| &*its.bytes).collect();
        let expected: Vec<&[u8]> = is_there.then_some(ICON).into_iter().collect();
        if shown != expected {
            return Err(format!("{} pictures, {is_there}", shown.len()));
        }
        self.reaches(format!("{} pictures", shown.len()));
        Ok(())
    }

    fn switch_is_right(&self, page: &CatalogPage, facts: &Facts) -> Result<(), String> {
        let Some(switch) = &page.list.switch else {
            return match facts.computers.is_empty() {
                true => Ok(()),
                false => Err("there's no switch".to_owned()),
            };
        };
        // Computers that don't share it have no common position.
        let is_known = self.has_fleet || facts.computers.len() == 1;
        if switch.on != is_known.then_some(self.is_on) {
            return Err(format!("it's {}, and not {switch:?}", self.is_on));
        }
        if is_known {
            self.reaches(format!("the switch is {}", self.is_on));
        }
        Ok(())
    }

    fn package_is_right(
        &self,
        page: &PackagePage,
        list: &CatalogPage,
        facts: &Facts,
    ) -> Result<(), String> {
        let is_known = !facts.computers.is_empty();
        let is_listed = LISTED.iter().any(|row| id_of(row) == page.id);
        let Some(its) = &page.its else {
            let is_right = !is_listed && !is_known || list.list.public.trouble.is_some();
            return is_right
                .then_some(())
                .ok_or_else(|| "it isn't there".to_owned());
        };
        let shown: Vec<_> = its.computers.iter().map(|on| &on.computer.key).collect();
        if !shown
            .into_iter()
            .eq(facts.computers.iter().map(|its| &its.key))
        {
            return Err("the computers aren't those of the facts".to_owned());
        }
        for on in &its.computers {
            let (state, version) = self.stands(&on.computer.key, &page.id);
            let chosen = version.map_or(Chosen::Nothing, |version| Chosen::Version {
                version: version.into(),
            });
            if (&on.state, on.seen, &on.chosen) != (&state, Seen::Now, &chosen) {
                return Err(format!("it's {state:?} {chosen:?}, and not {on:?}"));
            }
            let approve = (state == Stands::NeedsApproval).then_some("1.0.0");
            let asked = page
                .approvals
                .iter()
                .find(|(key, _)| *key == on.computer.key);
            let asked = asked.map(|(key, asked)| {
                assert_eq!(
                    (&asked.computer, &asked.what),
                    (&key.as_str().to_owned(), &What::ApproveHere)
                );
                &*asked.version
            });
            if on.approve.as_deref() != approve || asked != approve {
                return Err(format!("it can't be approved as it should: {on:?}"));
            }
        }
        if let Some(open) = page.under_way.iter().find(|its| its.is_installing) {
            return Err(format!("{open:?} never ends"));
        }
        if list.list.public.trouble.is_none() {
            self.button_is_right(page, &its.button, facts)?;
            self.reaches("a whole package");
        }
        Ok(())
    }

    fn button_is_right(
        &self,
        page: &PackagePage,
        button: &Button,
        facts: &Facts,
    ) -> Result<(), String> {
        let first = facts.computers.first();
        let version = first.and_then(|its| self.stands(&its.key, &page.id).1);
        let is_plugin = page.id == id(PLUGIN);
        let latest = if is_plugin { "2.0.0" } else { "1.0.0" };
        let expected = match (first, version) {
            _ if page.id == id(PERSONA) => Err(NoButton::NotInTheCatalog),
            (None, _) => Err(NoButton::NoComputer),
            (Some(_), None) => Ok(What::Add),
            (Some(_), Some(version)) if version != latest => {
                let from = Some(version.to_owned());
                Ok(What::Update { from })
            }
            _ => Err(NoButton::Installed),
        };
        match (expected, button, &page.review) {
            (Err(why), Button::None(its), None) if why == *its => Ok(()),
            (Ok(what), Button::Install { .. } | Button::Update { .. }, Some(asked))
                if asked.what == what
                    && first.is_some_and(|its| its.key.as_str() == asked.computer)
                    && asked.kind == PackageKind::from_word(&page.id.kind)
                    && (&*asked.name, &*asked.version) == (&*page.id.name, latest) =>
            {
                Ok(())
            }
            (expected, ..) => Err(format!("it's {expected:?}, and not {button:?}")),
        }
    }

    fn sheet_is_right(
        &self,
        page: &CatalogPage,
        sheet: &Sheet,
        facts: &Facts,
    ) -> Result<(), String> {
        let its = &self.there[&sheet.asked.computer.as_str().into()];
        let review = sheet.review.as_deref();
        match &sheet.state {
            state if is_open(state) || matches!(state, State::Checking | State::Signing) => {
                return Err(format!("it's {state:?} for ever"));
            }
            State::Reviewing => {
                let review = review.ok_or("there's no review")?;
                let made = its.made.get(&review.id).ok_or("nobody has made it")?;
                if made.body["review_digest"] != json!(review.digest)
                    || id(made.package).name != sheet.asked.name.as_str().into()
                {
                    return Err("the review is another one".to_owned());
                }
                if sheet.no_yes != Some(NoYes::Expired) {
                    return Err(format!("its time is over, and it says {:?}", sheet.no_yes));
                }
            }
            State::Saved(saved) => {
                let package = PackageId {
                    kind: sheet.asked.kind.word().into(),
                    name: sheet.asked.name.as_str().into(),
                };
                let shown = saved
                    .computers
                    .iter()
                    .map(|(its, here)| (&*its.id, here.clone()));
                let there = facts.computers.iter().map(|its| {
                    let (state, version) = self.stands(&its.key, &package);
                    let is_it = version == Some(&*saved.version);
                    let here = match state {
                        Stands::Ready { .. } if is_it => Here::Ready,
                        Stands::NeedsApproval if is_it => Here::NeedsApproval,
                        _ => Here::NotKnown,
                    };
                    (its.key.as_str(), here)
                });
                let (shown, there): (Vec<_>, Vec<_>) = (shown.collect(), there.collect());
                if shown != there {
                    return Err(format!("it's {there:?}, and the sheet has {shown:?}"));
                }
                self.reaches("a sheet that is done");
            }
            State::NeverArrived => {
                let mut attempts = its.attempts.values();
                let is_it = |attempt: &Attempt| {
                    review.is_some_and(|review| attempt.params["review_id"] == json!(review.id))
                };
                if attempts.any(|attempt| attempt.refused.is_none() && is_it(attempt)) {
                    return Err("it has arrived".to_owned());
                }
            }
            // The page says itself what is wrong, and most of these have a button.
            State::Failed(_) | State::Refused(_) | State::NotSent(_) => {}
            state => return Err(format!("nobody knows {state:?}")),
        }
        self.text_is_right(page, sheet)
    }

    fn text_is_right(&self, page: &CatalogPage, sheet: &Sheet) -> Result<(), String> {
        match (&sheet.text, &page.text) {
            (Some(its), Some(text)) if its.state == TextState::Ready && its.id == text.id => {
                let TextContent::Source { .. } = &text.content else {
                    return Err("it's another text".to_owned());
                };
                Ok(())
            }
            (Some(its), None) if its.state == TextState::Failed => Ok(()),
            (None, None) => Ok(()),
            (its, text) => Err(format!("{its:?} with a text: {}", text.is_some())),
        }
    }
}

fn is_open(state: &State) -> bool {
    matches!(state, State::Saving | State::NoReply { .. })
}

/// What has to be asked for so that a computer makes the review of this package.
fn asked_for(package: usize, computer: &ComputerKey) -> Asked {
    let id = id(package);
    let (what, version) = match package {
        PERSONA => (What::ApproveHere, "1.0.0"),
        PLUGIN => {
            let from = Some("1.0.0".to_owned());
            (What::Update { from }, "2.0.0")
        }
        _ => (What::Add, "1.0.0"),
    };
    Asked {
        computer: computer.as_str().to_owned(),
        what,
        kind: PackageKind::from_word(&id.kind),
        name: id.name.to_string(),
        version: version.to_owned(),
        content: None,
        title: None,
    }
}

/// What the person taps on the sheet.
fn on_sheet(sheet: &Sheet, dice: &mut Dice) -> OnCatalog {
    let version = sheet.version;
    if let Some(text) = &sheet.text {
        return match text.state {
            TextState::Failed => OnCatalog::ReadAgain,
            _ => OnCatalog::CloseText,
        };
    }
    // Few ways lead to a request that goes once more, and ticks that sign take the most steps. So whoever has come so far goes on.
    let is_going_again = sheet.choices_are_fixed || sheet.state == State::NeverArrived;
    if !is_going_again && sheet.ticks_allow.is_none() && dice.once_in(12) {
        return OnCatalog::CloseSheet;
    }
    let Some(review) = sheet
        .review
        .as_deref()
        .filter(|_| sheet.state == State::Reviewing)
    else {
        return match &sheet.state {
            State::Saved(_) => OnCatalog::CloseSheet,
            // They answer Android's prompt, and nothing else can be tapped.
            State::Signing => OnCatalog::CloseText,
            _ => OnCatalog::CheckAgain,
        };
    };
    match &sheet.no_yes {
        Some(NoYes::Choose { list, .. }) => {
            let choices = review.choices.iter().find(|its| its.key == *list);
            let choices = choices.expect("a list of the review");
            let choice = dice.one_of(&choices.options).expect("something to choose");
            OnCatalog::Choose {
                version,
                list: list.clone(),
                choice: choice.id.clone(),
                on: true,
            }
        }
        Some(NoYes::ReadingTicks) => OnCatalog::CloseText,
        Some(NoYes::TicksNotRead) => OnCatalog::ReadTicksAgain,
        // Mostly they scroll to the last row before they press.
        None if sheet.waits_for_the_end && !dice.once_in(8) => {
            OnCatalog::RowsWereRead(sheet.rows.expect("something to read").id)
        }
        // Now and then they tick somebody else first.
        None | Some(NoYes::CannotSign(_))
            if !is_going_again && review.plugins().next().is_some() && dice.once_in(12) =>
        {
            let list = &review.choices[0];
            let choice = dice.one_of(&list.options).expect("something to choose");
            OnCatalog::Choose {
                version,
                list: list.key.clone(),
                choice: choice.id.clone(),
                on: dice.once_in(2),
            }
        }
        None if !is_going_again && review.flows().next().is_some() && dice.once_in(3) => {
            let flow = review.flows().next().expect("it has one");
            OnCatalog::OpenSource {
                version,
                package: flow.package.clone(),
            }
        }
        None => OnCatalog::Yes(Drawn {
            version,
            choices: sheet.choices,
            review: review.id.clone(),
            digest: review.digest.clone(),
        }),
        Some(_) => OnCatalog::CheckAgain,
    }
}

/// The catalog, and somebody who looks what it asks for without a page.
struct Watched {
    catalog: Catalog,
    is_open: bool,
    out: BTreeMap<Number, &'static str>,
    /// The toy hears of it, so that the world can name the life in which it was.
    wrong: Wrong,
}

type Wrong = Arc<Mutex<Option<String>>>;

impl Feature for Watched {
    const NAME: &'static str = Catalog::NAME;
    const CHANGES: &'static [(&'static str, &'static str)] = Catalog::CHANGES;
    const KEEPS: usize = Catalog::KEEPS;
    const LASTS: usize = Catalog::LASTS;
    const FETCHES: bool = Catalog::FETCHES;
    type Open = OpenCatalog;
    type Input = OnCatalog;
    type Page = CatalogPage;

    fn new(random: Random) -> Self {
        Self {
            catalog: Catalog::new(random),
            is_open: false,
            out: BTreeMap::new(),
            wrong: Wrong::default(),
        }
    }

    fn hears(
        &mut self,
        event: Event<OpenCatalog, OnCatalog>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Vec<Order<OpenCatalog, CatalogPage>> {
        match &event {
            Event::Answered(number, _)
            | Event::WatchEnded(number, _)
            | Event::Fetched(number, _) => {
                self.out.remove(number);
            }
            Event::Opened(..) => self.is_open = true,
            Event::Closed(_) => self.is_open = false,
            _ => {}
        }
        let orders = self.catalog.hears(event, facts, now);
        for order in &orders {
            match order {
                Order::Ask { number, call, .. } | Order::Watch { number, call, .. } => {
                    self.out.insert(*number, call.operation);
                }
                Order::Fetch { number, .. } => {
                    self.out.insert(*number, "the web");
                }
                Order::Forget(number) => {
                    self.out.remove(number);
                }
                _ => {}
            }
        }
        let is_needed = |operation: &&str| self.is_open || **operation == *STATUS;
        if !self.out.values().all(is_needed) {
            let mut wrong = self.wrong.lock().expect("nobody has panicked");
            wrong.get_or_insert_with(|| format!("without a page: {:?}", self.out));
        }
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        self.catalog.wake_at()
    }
}

impl Toy for Computers {
    type Feature = Watched;

    fn begins(&self, random: Random) -> Watched {
        // The screen opens its page once more with what it had.
        *self.told.borrow_mut() = self.opened.as_ref().map(Told::of).unwrap_or_default();
        Watched {
            wrong: self.wrong.clone(),
            ..Watched::new(random)
        }
    }

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenCatalog> {
        // An installation takes many steps, so they mostly stay on the page that they have.
        if self.opened.is_some() && !dice.once_in(4) {
            return None;
        }
        let packages = [
            None,
            Some(SKILL),
            Some(FLOW),
            Some(FLOW),
            Some(PLUGIN),
            Some(PERSONA),
        ];
        let package = packages[dice.below(packages.len())].map(id);
        // Often the sheet is there at once, as when it comes from another page of the app.
        let sheet = dice.one_of(&facts.computers).filter(|_| dice.once_in(2));
        let sheet = sheet.map(|its| {
            let package = [
                SKILL, FLOW, FLOW, FLOW, PLUGIN, PLUGIN, PLUGIN, PLUGIN, PLUGIN, PERSONA,
            ][dice.below(10)];
            asked_for(package, &its.key)
        });
        let open = OpenCatalog {
            view: view(dice),
            package,
            sheet,
        };
        *self.told.borrow_mut() = Told::of(&open);
        self.opened = Some(open.clone());
        Some(open)
    }

    fn does(&mut self, page: &CatalogPage, dice: &mut Dice) -> Option<OnCatalog> {
        if let Some(sheet) = &page.sheet
            && !dice.once_in(12)
        {
            let input = on_sheet(sheet, dice);
            if let OnCatalog::Yes(drawn) = &input {
                self.yeses
                    .push((drawn.review.clone(), drawn.digest.clone()));
            }
            return Some(input);
        }
        let ids: Vec<PackageId> = page.list.rows.iter().map(|row| row.id.clone()).collect();
        let mut told = self.told.borrow_mut();
        if let Some(package) = &page.package
            && !dice.once_in(3)
        {
            let approvals = package.approvals.iter().map(|(_, asked)| asked);
            let asked: Vec<&Asked> = approvals.chain(&package.review).collect();
            if let Some(asked) = dice.one_of(&asked) {
                return Some(OnCatalog::Review((*asked).clone()));
            }
        }
        Some(match dice.below(8) {
            0 => {
                told.view = view(dice);
                OnCatalog::Looks(told.view.clone())
            }
            1 | 2 => {
                told.in_sight = ids.into_iter().filter(|_| !dice.once_in(3)).collect();
                OnCatalog::InSight {
                    packages: told.in_sight.clone(),
                }
            }
            3 => OnCatalog::TryAgain,
            4 => {
                told.package = None;
                OnCatalog::ClosePackage
            }
            5 => {
                let switch = page.list.switch.as_ref()?;
                OnCatalog::TapSwitch {
                    seen: switch.tap?,
                    on: !switch.on?,
                }
            }
            _ => {
                let package = id([SKILL, FLOW, FLOW, PLUGIN, PERSONA][dice.below(5)]);
                told.package = Some(package.clone());
                OnCatalog::OpenPackage(package)
            }
        })
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params = read(&call.params);
        // The first one is from before a computer was told what an app understands.
        if *computer == key(1) && params.get("accepts").is_some() {
            return Said::Refused("invalid_params");
        }
        let review = params["review_id"].as_str().unwrap_or_default();
        if matches!(call.operation, GET | SOURCE | PICKED)
            && let Some((code, detail)) = self.is_over(computer, review)
        {
            return refuses(code, &detail);
        }
        match call.operation {
            INSTALLED => says(&self.installed(computer)),
            PREPARE => self.prepares(computer, &params),
            GET => says(&self.there[computer].made[review].body),
            SOURCE => self.source(computer, review, &params),
            PICKED => {
                let review = &self.there[computer].made[review].body;
                assert_eq!(params["review_digest"], review["review_digest"]);
                says(&answer_for_ticks(review, &params["selections"]))
            }
            STATUS => {
                let name = params["request_key"].as_str().expect("a name");
                let attempt = self.there[computer].attempts.get(name);
                self.reaches("asked what became of it");
                if attempt.is_none() {
                    self.never_heard_of.insert(name.to_owned());
                }
                says(&match attempt.map(|attempt| attempt.refused) {
                    None => json!({"state": "unknown"}),
                    Some(None) => json!({"state": "applied", "generation": 3}),
                    Some(Some(code)) => json!({"state": "refused", "code": code}),
                })
            }
            other => panic!("nobody asks for {other}, and {COMPARE} neither"),
        }
    }

    fn frame(&mut self, _: &ComputerKey, call: &Call) -> Option<Vec<u8>> {
        assert_eq!((call.operation, &*call.params), (WATCH, "{}"));
        let mut frame = FRAME.clone();
        frame["cursor"]["seq"] = json!(self.seq);
        Some(frame.to_string().into())
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params = read(&call.params);
        match call.operation {
            APPLY => self.applies(computer, params),
            SWITCH => self.switches(&params),
            other => panic!("nobody changes {other}"),
        }
    }

    fn fetches(&mut self, path: &str) -> Fetched {
        let page = |rows: &[Value], cursor: Option<&str>| {
            let mut page = json!({"schema": "ck-catalog-browse/v1", "packages": rows});
            if let Some(cursor) = cursor {
                page["cursor"] = json!(cursor);
            }
            page.to_string().into_bytes()
        };
        let icon = |digest: &str| format!("/v1/connectors/icons/{digest}");
        let body = match path {
            "/v1/browse?limit=50" => page(&LISTED[..3], Some("next")),
            "/v1/browse?limit=50&cursor=next" => page(&LISTED[3..], None),
            _ if path == icon(&sha(ICON)) => ICON.to_vec(),
            _ if path == icon(&wrong_picture()) => OTHER_ICON.to_vec(),
            _ => panic!("nobody asks for {path}"),
        };
        Fetched { status: 200, body }
    }

    fn is_now(&mut self, now: Now) {
        self.now = now;
    }

    fn may_sign(&self, _: &ComputerKey) -> SigningHere {
        signer()
    }

    fn signs(&mut self, bytes: &[u8]) -> Vec<u8> {
        approval_key().sign(bytes)
    }

    fn moves(&mut self, dice: &mut Dice) {
        self.seq += 1;
        match dice.below(7) {
            0 => self.chosen[SKILL] = self.chosen[SKILL].is_none().then_some("1.0.0"),
            1 => self.chosen[FLOW] = self.chosen[FLOW].is_none().then_some("1.0.0"),
            2 => {
                let version = if dice.once_in(2) { "1.0.0" } else { "2.0.0" };
                self.chosen[PLUGIN] = Some(version);
            }
            3 => {
                let computer = key([1, 2, 3][dice.below(3)]);
                let its = self.its(&computer);
                its.has_approved = !its.has_approved;
            }
            4 => self.releases[dice.below(4)] += 1,
            5 => (self.is_on, self.position) = (!self.is_on, self.position + 1),
            _ => self.users = agents(dice),
        }
    }

    /// What became of a request is asked also when nobody looks. [`Watched`] sees to it that nothing else is.
    fn works_alone(&self) -> bool {
        true
    }

    fn holds(&self, page: Option<&CatalogPage>, facts: &Facts) -> Result<(), String> {
        if let Some(wrong) = self.wrong.lock().expect("nobody has panicked").take() {
            return Err(wrong);
        }
        let attempts = self.there.values().map(|its| its.attempts.len());
        if attempts.sum::<usize>() > self.yeses.len() {
            return Err("more was asked for than the person has said yes to".to_owned());
        }
        let Some(page) = page else { return Ok(()) };
        if page
            .pictures
            .iter()
            .any(|its| sha(&its.bytes) != *its.digest)
        {
            return Err("a picture is another one".to_owned());
        }
        let mut faces = page.faces.iter();
        let is_its = |(id, face): &(_, _)| {
            let portrait = Portrait {
                of: Whose::Fonso(Clone::clone(id)),
                size: PortraitSize::Row,
            };
            *face == facts.face(&portrait)
        };
        if !faces.all(is_its) {
            return Err("a face is another one".to_owned());
        }
        if let Some(sheet) = &page.sheet {
            let word = match &sheet.state {
                State::Failed(NoReview::Refused(_)) => "sheet refused".to_owned(),
                state => {
                    let state = format!("{state:?}");
                    let word: String = state.chars().take_while(|c| c.is_alphanumeric()).collect();
                    format!("sheet {word}")
                }
            };
            self.reaches(word);
            if matches!(sheet.line, Some(Line::NotSent(_))) {
                self.reaches("a yes that never left");
            }
            if page.text.is_some() {
                self.reaches("a program");
            }
            let mut done = self.done.iter();
            let is_saved = matches!(sheet.state, State::Saved(_));
            if is_saved && !done.any(|its| *its.name == *sheet.asked.name) {
                return Err("nobody has installed it".to_owned());
            }
        }
        let package = page.package.as_ref();
        if package.is_some_and(|its| its.under_way.iter().any(|its| its.is_installing)) {
            self.reaches("it's being installed");
        }
        Ok(())
    }

    fn is_right(&self, _: &OpenCatalog, page: &CatalogPage, facts: &Facts) -> Result<(), String> {
        let told = self.told.borrow().clone();
        let names = facts.computers.iter().map(|its| (&its.key, &its.name));
        if !names.eq(page.computers.iter().map(|(key, name)| (key, name))) {
            return Err("the computers aren't those of the facts".to_owned());
        }
        self.list_is_right(page, facts)?;
        self.switch_is_right(page, facts)?;
        let package = page.package.as_deref();
        if package.map(|its| &its.id) != told.package.as_ref() {
            return Err("another package is open".to_owned());
        }
        if let Some(package) = package {
            self.package_is_right(package, page, facts)?;
            let its = package.its.as_ref().filter(|_| package.id == id(PERSONA));
            if let Some(its) = its {
                let users: Vec<String> = (its.users.fonsos.iter())
                    .map(|user| user.id.as_str().to_owned())
                    .collect();
                let faces = page.faces.iter().map(|(id, _)| id.as_str().to_owned());
                let faces: Vec<String> = faces.take(users.len()).collect();
                if users != self.users || faces != users {
                    return Err(format!("{:?} use it, and not {users:?}", self.users));
                }
                self.reaches("faces");
            }
        }
        match &page.sheet {
            Some(sheet) => self.sheet_is_right(page, sheet, facts),
            None => Ok(()),
        }
    }
}

impl Told {
    fn of(open: &OpenCatalog) -> Self {
        Self {
            view: open.view.clone(),
            package: open.package.clone(),
            in_sight: Vec::new(),
        }
    }
}

fn view(dice: &mut Dice) -> View {
    let filters = [Filter::All, Filter::All, Filter::Skills, Filter::Flows];
    let searches = ["", "", "", "linear", "tidy", "stamp"];
    View {
        filter: filters[dice.below(filters.len())],
        search: searches[dice.below(searches.len())].to_owned(),
        top: None,
    }
}

#[test]
fn the_catalog_keeps_every_promise() {
    let reached = Reached::default();
    let lives = std::env::var("LIVES")
        .ok()
        .and_then(|lives| lives.parse().ok());
    run(
        |dice| Computers::new(dice, &reached),
        // The same request goes again only about seven times in a thousand lives.
        0..lives.unwrap_or(2_000),
    );
    let reached = reached.borrow();
    let expected = [
        "a whole list",
        "a whole package",
        "0 pictures",
        "1 pictures",
        "faces",
        "the switch is true",
        "the switch is false",
        "switched",
        "switch setting_changed",
        "package 0 is done",
        "package 1 is done",
        "package 2 is done",
        "package 3 is done",
        "operator_declined",
        "review_changed",
        "grant_containers_mismatch",
        "signed permissions",
        "asked what became of it",
        "the same request again",
        "it's being installed",
        "a sheet that is done",
        "a program",
        "sheet Checking",
        "sheet Reviewing",
        "sheet Signing",
        "sheet Saving",
        "sheet Saved",
        "sheet NoReply",
        "sheet NeverArrived",
        "sheet Refused",
        "sheet refused",
        "a yes that never left",
    ];
    let too_few = expected.iter().filter(|its| {
        let count = reached.get(**its).copied().unwrap_or_default();
        count <= 10
    });
    let too_few: Vec<_> = too_few.collect();
    assert!(too_few.is_empty(), "too few of {too_few:?} in {reached:?}");
}

// What the toy world doesn't look at: how a tap is sent, what lasts, and which clock counts.

type Orders = Vec<Order<OpenCatalog, CatalogPage>>;

/// A phone with a storage.
struct Hand {
    phone: Phone<Catalog>,
    kept: BTreeMap<Key, Vec<u8>>,
}

impl Hand {
    fn begins(facts: Facts, kept: BTreeMap<Key, Vec<u8>>) -> (Self, Orders) {
        let mut phone = Phone {
            feature: Catalog::new(Random::system()),
            facts: Arc::new(facts),
            now: later(0),
            shown: None,
        };
        phone.now = later(0);
        let mut hand = Self { phone, kept };
        let orders = hand.hears(Event::Facts);
        (hand, orders)
    }

    /// Gives back everything that isn't the page and hasn't to do with the storage, but for what lasts.
    fn hears(&mut self, event: Event<OpenCatalog, OnCatalog>) -> Orders {
        let mut others = Vec::new();
        let mut events = std::collections::VecDeque::from([event]);
        while let Some(event) = events.pop_front() {
            for order in self.phone.hears(event) {
                match order {
                    Order::Find(key) => {
                        let value = self.kept.get(&key).cloned();
                        events.push_back(Event::Found(key, value.into()));
                    }
                    Order::Keep { key, value, .. } if key.place == Place::Passing => {
                        self.kept.extend(value.map(|value| (key, value)));
                    }
                    other => others.push(other),
                }
            }
        }
        others
    }

    fn does(&mut self, input: OnCatalog) -> Orders {
        self.hears(Event::Input(crate::by_hand::PAGE, input))
    }

    fn opens(&mut self, open: OpenCatalog) -> Orders {
        self.hears(Event::Opened(crate::by_hand::PAGE, open))
    }

    fn learns(&mut self, facts: Facts) -> Orders {
        self.phone.facts = Arc::new(facts);
        self.hears(Event::Facts)
    }

    fn answers(&mut self, number: Number, answer: &Value) -> Orders {
        let body = json!({ "result": answer }).to_string().into();
        self.hears(Event::Answered(number, Ok(body)))
    }

    fn sheet(&self) -> &Sheet {
        self.phone.page().sheet.as_ref().expect("an open sheet")
    }

    /// The sheet for the skill is open, and the person has read the review.
    fn reads_a_review(facts: Facts) -> (Self, Drawn) {
        let (mut hand, _) = Self::begins(facts, BTreeMap::new());
        let orders = hand.opens(with_the_sheet(1));
        let number = asked(&orders, PREPARE);
        let mut review = REVIEWS[SKILL].clone();
        review["expires_at_ms"] = json!(hand.phone.now.real + 600_000);
        hand.answers(number, &review);
        hand.phone.now = later(1_000);
        let sheet = hand.sheet();
        assert_eq!((&sheet.state, &sheet.no_yes), (&State::Reviewing, &None));
        let review = sheet.review.as_ref().expect("a review");
        let drawn = Drawn {
            version: sheet.version,
            choices: sheet.choices,
            review: review.id.clone(),
            digest: review.digest.clone(),
        };
        (hand, drawn)
    }
}

fn with_the_sheet(computer: u32) -> OpenCatalog {
    OpenCatalog {
        package: Some(id(SKILL)),
        sheet: Some(asked_for(SKILL, &key(computer))),
        ..OpenCatalog::default()
    }
}

/// The numbers of the questions for this operation.
fn all_asked(orders: &Orders, operation: &str) -> Vec<Number> {
    let asks = orders.iter().filter_map(|order| match order {
        Order::Ask { number, call, .. } if call.operation == operation => Some(*number),
        _ => None,
    });
    asks.collect()
}

fn asked(orders: &Orders, operation: &str) -> Number {
    let all = all_asked(orders, operation);
    let [number] = all[..] else {
        panic!("not one {operation}: {orders:?}");
    };
    number
}

fn taps(orders: Orders) -> Vec<Tap> {
    let taps = orders.into_iter().filter_map(|order| match order {
        Order::Tap(tap) => Some(tap),
        _ => None,
    });
    taps.collect()
}

fn two() -> [Computer; 2] {
    [
        computer(1, "studio", Some(1)),
        computer(2, "attic", Some(2)),
    ]
}

#[test]
fn the_catalog_delivers_access_ticks_to_the_review() {
    let (mut hand, _) = Hand::begins(facts(&two()), BTreeMap::new());
    let mut reply = read(include_str!(
        "../../fixtures/persona-update-more-access-1225/review.json"
    ));
    let review = &mut reply["result"];
    review["expires_at_ms"] = json!(hand.phone.now.real + 600_000);
    let asked_for = Asked {
        computer: key(1).as_str().to_owned(),
        what: What::Update {
            from: Some("1.2.4".to_owned()),
        },
        kind: PackageKind::Persona,
        name: "@cortexkit/persona-swe-head".to_owned(),
        version: "1.2.5".to_owned(),
        title: None,
        content: None,
    };
    let orders = hand.opens(OpenCatalog {
        sheet: Some(asked_for),
        ..OpenCatalog::default()
    });
    hand.answers(asked(&orders, PREPARE), review);
    hand.phone.now = later(1_000);
    let sheet = hand.sheet();
    assert_eq!(sheet.no_yes, Some(NoYes::AllowMoreAccess));
    let (version, package) = (sheet.version, sheet.access[0].package.clone());
    hand.does(OnCatalog::TickAccess {
        version,
        package: package.clone(),
        on: true,
    });
    assert!(hand.sheet().access[0].ticked);
    assert!(hand.sheet().can_say_yes);
    hand.does(OnCatalog::TickAccess {
        version,
        package,
        on: false,
    });
    assert!(!hand.sheet().access[0].ticked);
    assert_eq!(hand.sheet().no_yes, Some(NoYes::AllowMoreAccess));
}

/// The yes goes once, behind the record of it, and with exactly what was drawn.
#[test]
fn a_yes_is_written_down_before_it_goes_and_goes_once() {
    let (mut hand, drawn) = Hand::reads_a_review(facts(&two()));
    let orders = hand.does(OnCatalog::Yes(drawn.clone()));
    let [
        Order::Keep {
            key,
            value: Some(value),
            ..
        },
        Order::Tap(tap),
    ] = &orders[..]
    else {
        panic!("{orders:?}");
    };
    assert_eq!(*key, Key::lasting("requests"));
    let Change::Call {
        call, lane, check, ..
    } = &tap.change
    else {
        panic!("it's a call of its own");
    };
    assert_eq!((call.operation, *check), (APPLY, Some(300_000)));
    assert!(matches!(lane, Lane::InTurn(_)));
    assert_eq!(
        (tap.computer, tap.until),
        (ComputerId(1), Some(later(31_000).steady))
    );
    let params = read(&call.params);
    assert_eq!(params["review_id"], json!(drawn.review));
    assert_eq!(params["review_digest"], json!(drawn.digest));
    let name = params["request_key"].as_str().expect("a name").to_owned();
    assert_eq!(name.len(), 32);
    // A second finger finds nothing to say yes to.
    assert_eq!(hand.does(OnCatalog::Yes(drawn)), []);
    // The app ends before an answer has come. The next core asks what became of it, also without a page.
    let kept = BTreeMap::from([(key.clone(), value.clone())]);
    let (mut next, orders) = Hand::begins(facts(&two()), kept);
    let [Order::Ask { number, call, .. }] = &orders[..] else {
        panic!("{orders:?}");
    };
    assert_eq!(
        (call.operation, read(&call.params)),
        (STATUS, json!({ "request_key": name }))
    );
    let number = *number;
    // The page is opened for the same package, and shows that request.
    let orders = next.opens(with_the_sheet(1));
    assert_eq!(all_asked(&orders, PREPARE), []);
    assert_eq!(next.sheet().state, State::NoReply { is_asking: true });
    let page = next.phone.page().package.clone().expect("a package");
    assert_eq!(page.under_way.len(), 1);
    next.answers(number, &json!({"state": "applied", "generation": 3}));
    assert!(matches!(next.sheet().state, State::Saved(_)));
}

/// The person is asked once for the installation and for what is ticked. Then the record is written, with the signature in it, and then the
/// request leaves. The words come from this phone, and a prompt whose sheet is closed goes.
#[test]
fn ticks_for_all_computers_are_signed_before_anything_is_written_down() {
    let studio = Computer {
        signing: signer(),
        clock_ahead: Some(later(0).real - later(0).steady),
        ..computer(1, "studio", Some(1))
    };
    let mut there = facts(&[studio, computer(2, "attic", Some(2))]);
    let ada = "agent_0000000000000002";
    there.fonsos = Arc::new([fonso(ada, "Ada", Some(ComputerId(1)))]);
    let (mut hand, _) = Hand::begins(there, BTreeMap::new());
    let orders = hand.opens(OpenCatalog {
        package: Some(id(PLUGIN)),
        sheet: Some(asked_for(PLUGIN, &key(1))),
        ..OpenCatalog::default()
    });
    let mut review = REVIEWS[PLUGIN].clone();
    review["review_digest"] = json!(sha(b"a review"));
    review["expires_at_ms"] = json!(later(600_000).real);
    promises(&mut review, later(0));
    // The computer has ticked her in advance, so it's asked at once.
    let orders = hand.answers(asked(&orders, PREPARE), &review);
    let number = asked(&orders, PICKED);
    assert_eq!(hand.sheet().no_yes, Some(NoYes::ReadingTicks));
    let chosen = json!({"alfonsos": [ada]});
    hand.answers(number, &answer_for_ticks(&review, &chosen));
    let before = hand.phone.page().words.clone();
    let mut facts = (*hand.phone.facts).clone();
    facts.check_by = package_words::CheckBy::Icon;
    hand.learns(facts);
    let after = &hand.phone.page().words;
    let button = |words: &phone_all::CatalogWords| {
        words
            .install
            .as_ref()
            .unwrap()
            .yes
            .as_ref()
            .unwrap()
            .button
            .clone()
    };
    assert_ne!(button(&before), button(after));
    assert!(Arc::ptr_eq(
        before.review.as_ref().unwrap(),
        after.review.as_ref().unwrap()
    ));
    assert!(Arc::ptr_eq(&before.rows, &after.rows));
    let Some(TicksAllow::These(all)) = &hand.sheet().ticks_allow else {
        panic!("{:?}", hand.sheet().ticks_allow);
    };
    let package = &*id(PLUGIN).name;
    assert_eq!(
        all[0].lines[0].text,
        format!("Ada may read issues with {package}.")
    );
    let computers = all[0].permission.computers.iter();
    let computers: Vec<_> = computers.map(|its| its.name.as_deref()).collect();
    assert_eq!(computers, [Some("studio"), Some("attic")]);

    // One row, and the button waits for it as for many.
    assert!(hand.sheet().waits_for_the_end);
    let rows = hand.sheet().rows.expect("one row");
    hand.does(OnCatalog::RowsWereRead(rows.id));

    let signs = |hand: &mut Hand| {
        let sheet = hand.sheet();
        let its = sheet.review.as_ref().expect("a review");
        let drawn = Drawn {
            version: sheet.version,
            choices: sheet.choices,
            review: its.id.clone(),
            digest: its.digest.clone(),
        };
        let orders = hand.does(OnCatalog::Yes(drawn));
        let [
            Order::Sign {
                number,
                bytes,
                sentence: Sentence::InstallsWithPermissions,
            },
        ] = &orders[..]
        else {
            panic!("{orders:?}");
        };
        (*number, bytes.clone())
    };
    hand.phone.now = later(1_000);
    let (number, _) = signs(&mut hand);
    assert_eq!(hand.sheet().state, State::Signing);
    // The phone was locked, and the core ends the prompt.
    assert_eq!(hand.hears(Event::Locked), []);
    assert_eq!(hand.hears(Event::Signed(number, SignEnd::Cancelled)), []);
    assert_eq!(hand.sheet().line, Some(Line::NothingApproved));

    hand.phone.now = later(2_000);
    let (number, bytes) = signs(&mut hand);
    let signature = approval_key().sign(&bytes);
    let orders = hand.hears(Event::Signed(number, SignEnd::Signature(signature)));
    let [
        Order::Keep {
            value: Some(kept), ..
        },
        Order::Keep {
            key: sealed,
            value: Some(signed),
            ..
        },
        Order::Tap(tap),
    ] = &orders[..]
    else {
        panic!("{orders:?}");
    };
    let Change::Call { call, .. } = &tap.change else {
        panic!("it's a call of its own");
    };
    let params = read(&call.params);
    assert!(is_signed(&review, &params, hand.phone.now));
    let container = params["grant_containers"][0]["container_b64url"].as_str();
    let container = container.expect("a text");
    let text = |value: &Vec<u8>| String::from_utf8(value.clone()).expect("a text");
    assert!(text(signed).contains(container) && !text(kept).contains(container));
    assert_eq!(sealed.place, Place::Sealed);
    // The storage was full. The page says it, and the next yes asks the person anew.
    let not_stored = TapEnd::NotStored { is_full: true };
    let orders = hand.hears(Event::Tapped(tap.number, not_stored));
    let gone = |order: &Order<_, _>| matches!(order, Order::Keep { value: None, .. });
    assert_eq!(orders.iter().filter(|order| gone(order)).count(), 2);
    let line = Line::NotSent(phone_install::NotSent::NotStored);
    assert_eq!(hand.sheet().line, Some(line));

    hand.phone.now = later(3_000);
    let (number, _) = signs(&mut hand);
    assert_eq!(hand.does(OnCatalog::CloseSheet)[0], Order::Forget(number));
}

/// The permissions behind the ticks are about the machine of the attic. The name that the person has given to the attic stands there only when no
/// other paired computer says that it's that machine.
#[test]
fn a_machine_in_a_review_has_a_name_only_when_one_computer_has_its_id() {
    for (what, is_named) in [("the attic", true), ("nobody", false), ("two", false)] {
        let mut attic = computer(2, "attic", Some(2));
        let mut garage = computer(3, "garage", Some(3));
        match what {
            "nobody" => attic.machine = None,
            "two" => garage.machine.clone_from(&attic.machine),
            _ => {}
        }
        let mut there = facts(&[computer(1, "studio", Some(1)), attic, garage]);
        let ada = "agent_0000000000000002";
        there.fonsos = Arc::new([fonso(ada, "Ada", Some(ComputerId(1)))]);
        let (mut hand, _) = Hand::begins(there, BTreeMap::new());
        let orders = hand.opens(OpenCatalog {
            package: Some(id(PLUGIN)),
            sheet: Some(asked_for(PLUGIN, &key(1))),
            ..OpenCatalog::default()
        });
        let mut review = REVIEWS[PLUGIN].clone();
        review["review_digest"] = json!(sha(b"a review"));
        review["expires_at_ms"] = json!(later(600_000).real);
        promises(&mut review, later(0));
        let orders = hand.answers(asked(&orders, PREPARE), &review);
        let chosen = json!({"alfonsos": [ada]});
        hand.answers(asked(&orders, PICKED), &answer_for_ticks(&review, &chosen));
        let Some(TicksAllow::These(all)) = &hand.sheet().ticks_allow else {
            panic!("{:?}", hand.sheet().ticks_allow);
        };
        let computers = all[0].permission.computers.iter();
        let computers: Vec<_> = computers.map(|its| its.name.as_deref()).collect();
        assert_eq!(computers[0], Some("studio"));
        assert_eq!(
            computers[1] == Some("attic"),
            is_named,
            "{what}: {computers:?}"
        );
        assert_ne!(computers[1], Some("garage"), "{what}");
    }
}

/// After an installation every list is read anew, and one from before says nothing about it.
#[test]
fn after_an_installation_every_computer_is_read_anew() {
    let (mut hand, drawn) = Hand::reads_a_review(facts(&two()));
    let tap = taps(hand.does(OnCatalog::Yes(drawn))).remove(0);
    let done =
        json!({"result": {"state": "applied", "generation": 3, "pin_digest": "ab".repeat(32)}});
    let orders = hand.hears(Event::Tapped(
        tap.number,
        TapEnd::Done(done.to_string().into()),
    ));
    let readings = all_asked(&orders, INSTALLED);
    assert_eq!(readings.len(), 2);
    let here = |hand: &Hand| match &hand.sheet().state {
        State::Saved(saved) => saved.computers.iter().map(|its| its.1.clone()).collect(),
        state => panic!("{state:?}"),
    };
    let nobody: Vec<Here> = here(&hand);
    assert_eq!(nobody, [Here::NotKnown, Here::NotKnown]);
    let mut toy = Computers::new(&mut Dice::new(1), &Reached::default());
    toy.chosen[SKILL] = Some("1.0.0");
    let answer = toy.installed(&key(1));
    hand.answers(readings[0], &answer);
    assert_eq!(here(&hand), [Here::Ready, Here::NotKnown]);
    hand.answers(readings[1], &answer);
    assert_eq!(here(&hand), [Here::Ready, Here::Ready]);
}

/// The facts have the computer's clock against the steady one, and the review names an end by the computer's clock.
#[test]
fn a_review_ends_by_the_clock_of_its_computer() {
    let ahead = 3_600_000;
    let now = later(0);
    let studio = Computer {
        clock_ahead: Some(now.real - now.steady + ahead),
        ..computer(1, "studio", Some(1))
    };
    let (mut hand, _) = Hand::begins(facts(&[studio]), BTreeMap::new());
    let orders = hand.opens(with_the_sheet(1));
    let mut review = REVIEWS[SKILL].clone();
    review["expires_at_ms"] = json!(now.real + ahead + 500_000);
    hand.answers(asked(&orders, PREPARE), &review);
    assert_eq!(
        hand.sheet().end,
        Some(End::At {
            at: now.steady + 500_000
        })
    );
}

/// While the services of a computer start it refuses everything. Until it has said what it offers, nobody asks for its list, and the page
/// doesn't say that this phone isn't told.
#[test]
fn a_computer_is_asked_when_its_services_are_there() {
    let starting = Computer {
        offers: Offers::default(),
        ..computer(1, "studio", Some(1))
    };
    let (mut hand, _) = Hand::begins(facts(&[starting]), BTreeMap::new());
    let orders = hand.opens(OpenCatalog::default());
    assert_eq!(all_asked(&orders, INSTALLED), []);
    let orders = hand.learns(facts(&[computer(1, "studio", Some(1))]));
    asked(&orders, INSTALLED);
}

/// A question that was lost with its session is asked once more in the next one, and nobody has to tap for that.
#[test]
fn a_review_is_asked_for_again_in_a_new_session() {
    let (mut hand, _) = Hand::begins(facts(&two()), BTreeMap::new());
    let orders = hand.opens(with_the_sheet(1));
    let old = asked(&orders, PREPARE);
    let [_, attic] = two();
    let orders = hand.learns(facts(&[computer(1, "studio", Some(3)), attic]));
    asked(&orders, PREPARE);
    // The end of the old one comes behind that.
    let orders = hand.hears(Event::Answered(old, Err(Failure::Lost)));
    assert_eq!(orders, []);
    assert_eq!(hand.sheet().state, State::Checking);
}

/// A picture is shown only when its digest is right, wherever it comes from.
#[test]
fn a_picture_with_other_bytes_is_never_shown() {
    let path = |digest: &str| format!("/v1/connectors/icons/{digest}");
    let fetched = |orders: &Orders, wanted: &str| {
        let mut all = orders.iter().filter_map(|order| match order {
            Order::Fetch { number, path, .. } if path == wanted => Some(*number),
            _ => None,
        });
        all.next()
    };
    let digest = sha(ICON);
    let list = json!({"schema": "ck-catalog-browse/v1", "packages": &LISTED[..2]});
    // What is kept, what the web has, and whether the picture is there in the end.
    let cases = [
        (None, Some(ICON), true),
        (None, Some(OTHER_ICON), false),
        (Some(OTHER_ICON), Some(ICON), true),
        (Some(ICON), None, true),
    ];
    for (kept, web, is_there) in cases {
        let picture = Key::passing(format!("picture-{digest}"));
        let kept = kept.map(|bytes| (picture.clone(), bytes.to_vec()));
        let (mut hand, _) = Hand::begins(facts(&two()), kept.into_iter().collect());
        let orders = hand.opens(OpenCatalog::default());
        let number = fetched(&orders, "/v1/browse?limit=50").expect("the list");
        let answer = |body: &[u8]| Fetched {
            status: 200,
            body: body.to_vec(),
        };
        hand.hears(Event::Fetched(
            number,
            Ok(answer(list.to_string().as_bytes())),
        ));
        let orders = hand.does(OnCatalog::InSight {
            packages: LISTED[..2].iter().map(id_of).collect(),
        });
        let number = fetched(&orders, &path(&digest));
        assert_eq!(number.is_some(), web.is_some());
        if let Some((number, bytes)) = number.zip(web) {
            hand.hears(Event::Fetched(number, Ok(answer(bytes))));
        }
        let pictures = &hand.phone.page().pictures;
        assert_eq!(pictures.len(), usize::from(is_there));
        assert_eq!(
            hand.kept.get(&picture).map(Vec::as_slice) == Some(ICON),
            is_there
        );
    }
}

/// What a computer has said goes when it's unpaired, also when the same one is there again in the next moment.
#[test]
fn a_computer_that_is_paired_anew_has_said_nothing() {
    let (mut hand, _) = Hand::begins(facts(&[computer(1, "studio", Some(1))]), BTreeMap::new());
    let orders = hand.opens(OpenCatalog::default());
    let mut toy = Computers::new(&mut Dice::new(1), &Reached::default());
    toy.chosen[SKILL] = Some("1.0.0");
    hand.answers(asked(&orders, INSTALLED), &toy.installed(&key(1)));
    assert_eq!(hand.phone.page().list.rows.len(), 3);
    // The core has deleted it.
    hand.kept.clear();
    let anew = Computer {
        id: ComputerId(9),
        ..computer(1, "studio", None)
    };
    hand.learns(facts(&[anew]));
    assert_eq!(hand.phone.page().list.rows.len(), 0);
}

/// The Fonsos that a review lets the person choose from have their faces, and a project has its name.
#[test]
fn whoever_is_named_has_a_face_and_a_name() {
    let mut there = facts(&two());
    there.fonsos = Arc::new([Fonso {
        project: Some("garden".into()),
        project_id: Some("served-project".into()),
        ..fonso("agent_0000000000000002", "Ada", Some(ComputerId(1)))
    }]);
    let (mut hand, _) = Hand::begins(there, BTreeMap::new());
    let orders = hand.opens(OpenCatalog {
        package: Some(id(PERSONA)),
        sheet: Some(asked_for(PLUGIN, &key(1))),
        ..OpenCatalog::default()
    });
    let mut toy = Computers::new(&mut Dice::new(1), &Reached::default());
    toy.users = vec!["agent_0000000000000002".to_owned()];
    let mut installed = toy.installed(&key(1));
    for row in installed["packages"].as_array_mut().expect("rows") {
        row["used_by"]["projects"] = json!(["served-project"]);
    }
    let readings = all_asked(&orders, INSTALLED);
    hand.answers(readings[0], &installed);
    let orders = {
        let mut review = REVIEWS[PLUGIN].clone();
        review["review_digest"] = json!(sha(b"a review"));
        hand.answers(asked(&orders, PREPARE), &review)
    };
    let page = hand.phone.page();
    let users = &page
        .package
        .as_ref()
        .and_then(|its| its.its.as_ref())
        .expect("a page")
        .users;
    assert_eq!(users.fonsos[0].name.as_deref(), Some("Ada"));
    assert_eq!(users.projects[0].name.as_deref(), Some("garden"));
    let faces: Vec<&str> = page.faces.iter().map(|(id, _)| id.as_str()).collect();
    let all = [
        "agent_0000000000000002",
        "agent_0000000000000001",
        "agent_0000000000000003",
    ];
    assert_eq!(faces, all);
    let portraits = orders.iter().find_map(|order| match order {
        Order::Portraits(_, portraits) => Some(portraits.len()),
        _ => None,
    });
    assert_eq!(portraits, Some(3));
}
