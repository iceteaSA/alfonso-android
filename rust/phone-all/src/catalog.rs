//! Joins [`phone_catalog`], the packages that there are and where they're installed, and [`phone_install`], installing one of them after its
//! review, to the core.
//!
//! **Both are one page here.** The sheet with the review lies over the page of a package, which lies over the list. And they need each
//! other all the time: what a sheet says of an installation comes from the lists that the catalog reads, and after an installation
//! these lists are read anew.
//!
//! The rules of both live as long as the app. A request that has left goes on without its page, and what became of it is asked then, too.
//! Everything else is asked only while the page is open.

mod installing;
mod pictures;

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_catalog::{
    AskId, Body, Button, Call as TheirCall, CallId, Came, Catalog as Rules, Computer as Told,
    Event as Its, FetchId, Fetched as Got, Kept, List, Names, Now as TheirNow, Offers, OnComputer,
    Order as Wants, Package, PackageId, Seen, State, SwitchChange, SwitchEnd, SwitchId, View,
    WatchId,
};
use phone_feature::{
    Call, Change, Computer, ComputerId, ComputerKey, ComputerName, Event, Face, Facts, Failure,
    Feature, FonsoId, Key, LONGEST_CHECK, Lane, Millis, Now, Number, Numbers, Offer, Order,
    PageNumber, Portrait, PortraitSize, Random, Session, Tap, TapEnd, Whose,
};
use phone_install::{
    ApplyId, AskId as QuestionId, Asked, ChoiceKind, ChoicesVersion, Event as OfSheet, Here,
    Installed, InstalledPackage, PackageKind, Page as Sheet, RecordText, RowsId, SignId, Text,
    UnderWay, Version, What,
};
use phone_wire::services::ENTORHINAL;
use serde_json::json;

use installing::Installing;
pub use pictures::Picture;
use pictures::Pictures;

const INSTALLED: &str = "catalog.installed";
const SWITCH: &str = "catalog.auto_updates_set";
const APPLY: &str = "catalog.review_apply_checked";

/// Everything that a computer needs for a review and for what follows from it.
const REVIEWS: [&str; 4] = [
    "catalog.review_prepare",
    "catalog.review_get",
    "catalog.review_status",
    APPLY,
];

/// The rows that a screen can have in sight. More pictures at the same time would only fill the memory.
const IN_SIGHT: usize = 60;

type Orders = Vec<Order<OpenCatalog, CatalogPage>>;

/// What is on the screen when the page opens. A new core knows nothing of the last one, so everything that the person sees is here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenCatalog {
    /// What they search for, the filter, and the row at the top. The default is for a catalog that is opened afresh.
    pub view: View,
    /// The package whose page lies over the list.
    pub package: Option<PackageId>,
    /// The sheet that lies over it, by the [`asked`](Sheet::asked) of the last one.
    pub sheet: Option<Asked>,
}

/// What the person does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnCatalog {
    /// They search, filter, or have stopped moving in the list.
    Looks(View),
    /// These rows are on the screen now, always all of them. Their pictures are fetched.
    InSight {
        /// What is in them.
        packages: Vec<PackageId>,
    },
    /// Everything is to be read once more.
    TryAgain,
    /// They open the page of this package.
    OpenPackage(PackageId),
    /// They leave it. A sheet over it stays until it's closed itself.
    ClosePackage,
    /// They have tapped the switch for automatic updates.
    TapSwitch {
        /// The [`tap`](phone_catalog::Switch::tap) that was on the screen.
        seen: SwitchId,
        /// Where they want it.
        on: bool,
    },

    /// They want to see the review of this: the [`review`](PackagePage::review) of a package's page, or one of its
    /// [`approvals`](PackagePage::approvals). Nothing is installed by that.
    Review(Asked),
    /// They close the sheet. A request that is under way goes on.
    CloseSheet,
    /// They say yes to what is on the sheet.
    Yes(Drawn),
    /// They choose a thing on the sheet, or take it back.
    Choose {
        /// The version of the sheet on which it was done.
        version: Version,
        /// The key of the list.
        list: String,
        /// The id of the thing.
        choice: String,
        /// Whether it's chosen now.
        on: bool,
    },
    /// They tick or untick the extra access for an automation in the review.
    TickAccess {
        /// The version of the sheet on which it was done.
        version: Version,
        /// The flow's package.
        package: String,
        /// Whether the box is ticked now.
        on: bool,
    },
    /// The last one of the rows that the ticks allow was on the screen, see [`Sheet::rows`].
    RowsWereRead(RowsId),
    /// "Try again" where the sheet couldn't read what the ticks allow.
    ReadTicksAgain,
    /// The button of the sheet that asks once more. It never installs anything.
    CheckAgain,
    /// They want to read the program of a flow.
    OpenSource {
        /// The version of the sheet on which it was tapped.
        version: Version,
        /// The flow's package.
        package: String,
    },
    /// They want to compare the files of an update.
    OpenFiles {
        /// The version of the sheet on which it was tapped.
        version: Version,
        /// The package.
        package: String,
    },
    /// They want another try at a text that didn't come.
    ReadAgain,
    /// They go back from a text to the review.
    CloseText,
}

/// What was on the sheet when the person said yes, **as it was drawn** and not as the newest page has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drawn {
    /// The version of the sheet.
    pub version: Version,
    /// The version of what was chosen on it.
    pub choices: ChoicesVersion,
    /// The number of the review.
    pub review: String,
    /// Its digest.
    pub digest: String,
}

/// The page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogPage {
    /// The list, as the person wants to see it.
    pub list: Arc<List>,
    /// The page of a package over it.
    pub package: Option<Arc<PackagePage>>,
    /// The sheet over that.
    pub sheet: Option<Arc<Sheet>>,
    /// The program or the comparison that the sheet [names](Sheet::text), once it's there. The same number is always the same text.
    pub text: Option<Arc<Text>>,
    /// The pictures of the packages in sight and of the open one, as far as they're there. A row whose picture isn't among them has
    /// the sign of its kind.
    pub pictures: Arc<[Picture]>,
    /// The faces of all Fonsos that the open package and the sheet name.
    pub faces: Arc<[(FonsoId, Face)]>,
    /// What the computers are called, in the order of pairing. The sheet only has their keys and names.
    pub computers: Arc<[(ComputerKey, Arc<ComputerName>)]>,
}

/// The page of one package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackagePage {
    /// Which one.
    pub id: PackageId,
    /// What is known about it. `None` when neither the public list nor a computer has it, or not any more.
    pub its: Option<Package>,
    /// What the [button](Package::button) asks for, if there is one.
    pub review: Option<Asked>,
    /// What can be approved, for each computer where that's [needed](OnComputer::approve).
    pub approvals: Vec<(ComputerKey, Asked)>,
    /// The requests for this package that aren't over. One for an approval is only about its computer.
    pub under_way: Vec<UnderWay>,
}

/// What a number of ours stands for. The ids are those of the two crates.
#[derive(Clone, Debug, PartialEq)]
enum Ordered {
    Page(FetchId),
    Picture(Arc<str>),
    Reading(AskId),
    Watch(WatchId),
    Switch(CallId),
    Question(QuestionId),
    Sign(SignId),
    Request(ApplyId),
}

/// What everything here needs while one event is handled.
struct Turn<'a> {
    facts: &'a Facts,
    now: Now,
    numbers: &'a mut Numbers<Ordered>,
    orders: &'a mut Orders,
}

impl Turn<'_> {
    /// Nobody waits for this any more.
    fn forgets(&mut self, its: &Ordered) {
        // One that has just ended by itself isn't there any more.
        let number = self.numbers.take_its(its);
        self.orders.extend(number.map(Order::Forget));
    }

    /// The number stands in front of the order, because both need the whole turn.
    fn taps(&mut self, number: Number, computer: ComputerId, call: Call, until: Option<Millis>) {
        self.orders.push(Order::Tap(Tap {
            number,
            computer,
            change: Change::Call {
                call,
                // The computer asks the person before each of them, and it has one such question open at a time.
                lane: Lane::InTurn("asks-the-person".to_owned()),
                check: Some(LONGEST_CHECK),
            },
            until,
        }));
    }
}

/// The rules of both, and what they needn't know.
#[derive(Debug)]
pub struct Catalog {
    rules: Rules,
    installing: Installing,
    pictures: Pictures,
    random: Random,
    numbers: Numbers<Ordered>,
    /// What was kept and hasn't been brought back yet. Before that nothing begins: a list from the storage would come too late for the
    /// rules, and a request from before would be unknown to a sheet for the same package.
    waits_for: Vec<Key>,
    found: Vec<(Key, Vec<u8>)>,
    has_begun: bool,
    computers: Vec<Known>,
    /// The computers and the names as the rules were told of them last.
    told: Vec<Told>,
    named: Names,
    /// What the installing was told last for signatures, for each computer.
    signing: Vec<OfSheet>,
    /// The readings that are out, each with its computer and the moment when it was asked for.
    readings: Vec<(AskId, ComputerKey, Millis)>,
    page: Option<Opened>,
    /// The rules know that the person looks at the page.
    is_seen: bool,
    /// Something has happened that can have changed what the rules show.
    is_news: bool,
}

#[derive(Debug)]
struct Known {
    id: ComputerId,
    key: ComputerKey,
    session: Option<Session>,
    /// The rules know of this session.
    is_told: bool,
    /// What it offers in this session. `None` until it has said it.
    offers: Option<Offers>,
}

#[derive(Debug)]
struct Opened {
    number: PageNumber,
    package: Option<PackageId>,
    in_sight: Vec<PackageId>,
    /// What the rules have to show, as of their last event.
    made: Made,
    portraits: Vec<Portrait>,
    /// What the screen has got last.
    shown: Option<CatalogPage>,
}

#[derive(Clone, Debug)]
struct Made {
    list: Arc<List>,
    package: Option<Arc<PackagePage>>,
    sheet: Option<Arc<Sheet>>,
    text: Option<Arc<Text>>,
    fonsos: Vec<FonsoId>,
}

fn kept_public() -> Key {
    Key::passing("public")
}

fn kept_of(computer: &ComputerKey) -> Key {
    Key::passing(format!("computer-{}", computer.as_str()))
}

/// What the projects are called, by their ids. Only those in which there's a Fonso are known.
fn projects_in(facts: &Facts) -> Vec<(Arc<str>, Arc<str>)> {
    let fonsos = facts.fonsos.iter();
    let projects = fonsos.filter_map(|its| Some((its.project_id.clone()?, its.project.clone()?)));
    projects.collect::<BTreeMap<_, _>>().into_iter().collect()
}

fn told_of(computer: &Computer) -> Told {
    Told {
        key: computer.key.clone(),
        name: computer.name.name.clone(),
        machine: computer.machine.clone(),
        // What a service is called is a word of the screens, which have a table from the ids. So the page has only the ids.
        modules: Arc::new([]),
    }
}

fn names_in(facts: &Facts) -> Names {
    let fonsos = facts.fonsos.iter();
    Names {
        fonsos: fonsos
            .filter_map(|its| Some((its.id.clone(), its.name.clone()?)))
            .collect(),
        projects: projects_in(facts),
    }
}

/// `None` as long as one of the operations isn't known, because the rules would take it for a no.
fn offers_of(computer: &Computer) -> Option<Offers> {
    let offers = |operation| match computer.offers.of(ENTORHINAL, operation) {
        Offer::Yes => Some(true),
        Offer::No => Some(false),
        Offer::NotKnownYet => None,
    };
    let reviews: Option<Vec<bool>> = REVIEWS.into_iter().map(offers).collect();
    Some(Offers {
        review: reviews?.into_iter().all(|is_there| is_there),
        switch: offers(SWITCH)?,
    })
}

fn time(now: Now) -> TheirNow {
    let Now { steady, real } = now;
    TheirNow { steady, real }
}

fn call(its: TheirCall) -> Call {
    Call {
        service: its.service,
        operation: its.operation,
        params: its.params.to_owned(),
    }
}

fn came(result: Result<Vec<u8>, Failure>) -> Came {
    match result {
        Ok(body) => Came::Answer(Body(body)),
        Err(Failure::Refused { code, .. }) => Came::Refused(code),
        Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {
            Came::NoAnswer
        }
    }
}

fn package_of(asked: &Asked) -> PackageId {
    PackageId {
        kind: asked.kind.word().into(),
        name: asked.name.as_str().into(),
    }
}

/// What a computer has of a package, for the sheet of its installation.
fn held_there(id: &PackageId, computer: &OnComputer) -> Vec<InstalledPackage> {
    let state = |state: &State| match state {
        State::Ready { .. } => Here::Ready,
        State::NeedsApproval => Here::NeedsApproval,
        State::NotReady { waits_for } => Here::Waiting {
            modules: waits_for.iter().map(|its| its.id.to_string()).collect(),
        },
        State::NotAvailable => Here::NotAvailable,
        State::NotInstalled | State::Unknown => Here::NotKnown,
        State::Offline => Here::Offline,
    };
    let versions = computer.versions.iter().map(|its| InstalledPackage {
        kind: PackageKind::from_word(&id.kind),
        name: id.name.to_string(),
        version: its.version.to_string(),
        is_selected: its.is_chosen == Some(true),
        state: state(&its.state),
    });
    versions.collect()
}

/// What a tap on this page can ask for. The names and versions are those of the page.
fn asked_on(package: &Package, computer: &ComputerKey, what: What, version: &str) -> Asked {
    let row = &package.row;
    Asked {
        computer: computer.as_str().to_owned(),
        what,
        kind: PackageKind::from_word(&row.id.kind),
        name: row.id.name.to_string(),
        version: version.to_owned(),
        // Only for a skill from GitHub, and the catalog never offers a review of one.
        content: None,
        title: Some(row.title.text.to_string()),
    }
}

fn review_of(package: &Package) -> Option<Asked> {
    match &package.button {
        Button::Install { computer, version } => {
            Some(asked_on(package, &computer.key, What::Add, version))
        }
        Button::Update { computer, from, to } => {
            let from = Some(from.to_string());
            Some(asked_on(package, &computer.key, What::Update { from }, to))
        }
        Button::None(_) => None,
    }
}

fn approvals_of(package: &Package) -> Vec<(ComputerKey, Asked)> {
    let computers = package.computers.iter().filter_map(|its| {
        let key = &its.computer.key;
        let asked = asked_on(package, key, What::ApproveHere, its.approve.as_ref()?);
        Some((key.clone(), asked))
    });
    computers.collect()
}

/// Every Fonso that the open pages name, each once.
fn fonsos_on(package: Option<&PackagePage>, sheet: Option<&Sheet>) -> Vec<FonsoId> {
    let package = package.and_then(|package| package.its.as_ref());
    let of_package = package.into_iter().flat_map(|its| &its.users.fonsos);
    let of_package = of_package.map(|user| user.id.clone());
    let review = sheet.and_then(|sheet| sheet.review.as_deref());
    let used_by = review.and_then(|review| review.update.as_ref()?.used_by.as_ref());
    let users = used_by.into_iter().flat_map(|used_by| &used_by.users);
    let users = users.map(|user| &user.fonso);
    let proposal = review.and_then(|review| review.proposal.as_ref());
    let proposal = proposal
        .into_iter()
        .flat_map(|its| [&its.asked_by, &its.hires]);
    let choices = review.into_iter().flat_map(|review| &review.choices);
    let choices = choices.filter(|choices| choices.kind == ChoiceKind::Fonsos);
    let choices = choices.flat_map(|choices| &choices.options);
    let choices = choices.map(|choice| &choice.id);
    let of_sheet = users.chain(proposal.flatten()).chain(choices);
    let mut all: Vec<FonsoId> = Vec::new();
    for fonso in of_package.chain(of_sheet.map(|id| id.as_str().into())) {
        if !all.contains(&fonso) {
            all.push(fonso);
        }
    }
    all
}

fn portrait(fonso: &FonsoId) -> Portrait {
    Portrait {
        of: Whose::Fonso(fonso.clone()),
        size: PortraitSize::Row,
    }
}

impl Catalog {
    /// Gives an event to the catalog, and puts what it wants into orders of the core.
    fn tells(&mut self, event: Its, facts: &Facts, now: Now, orders: &mut Orders) {
        self.is_news = true;
        for want in self.rules.handle(event, time(now)) {
            self.does(want, facts, now, orders);
        }
    }

    fn does(&mut self, want: Wants, facts: &Facts, now: Now, orders: &mut Orders) {
        let numbers = &mut self.numbers;
        let mut turn = Turn {
            facts,
            now,
            numbers,
            orders,
        };
        match want {
            Wants::Fetch { fetch, path, time } => {
                let number = turn.numbers.give(Ordered::Page(fetch));
                let patience = time;
                turn.orders.push(Order::Fetch {
                    number,
                    path,
                    patience,
                });
            }
            Wants::ForgetFetch(fetch) => turn.forgets(&Ordered::Page(fetch)),
            Wants::Read {
                ask,
                computer,
                call: its,
                time,
            } => {
                // The rules read only where they know of a session, and they know the sessions of these facts.
                if let Some(session) = session_of(facts, &computer) {
                    self.readings.push((ask, computer, now.steady));
                    let number = turn.numbers.give(Ordered::Reading(ask));
                    turn.orders.push(Order::Ask {
                        number,
                        session,
                        call: call(its),
                        patience: time,
                    });
                }
            }
            Wants::ForgetRead(ask) => {
                self.readings.retain(|(its, ..)| *its != ask);
                turn.forgets(&Ordered::Reading(ask));
            }
            Wants::OpenWatch {
                watch,
                computer,
                call: its,
            } => {
                if let Some(session) = session_of(facts, &computer) {
                    let number = turn.numbers.give(Ordered::Watch(watch));
                    turn.orders.push(Order::Watch {
                        number,
                        session,
                        call: call(its),
                    });
                }
            }
            Wants::CloseWatch(watch) => turn.forgets(&Ordered::Watch(watch)),
            Wants::Switch {
                call,
                computer,
                change,
            } => {
                if let Some(its) = facts.computer_with_key(&computer) {
                    let number = turn.numbers.give(Ordered::Switch(call));
                    let call = switches(&change, &self.random.key());
                    turn.taps(number, its.id, call, None);
                }
            }
            Wants::Keep(what) => {
                let (key, about) = match &what {
                    Kept::Public => (kept_public(), None),
                    Kept::Computer(computer) => {
                        let its = facts.computer_with_key(computer);
                        let Some(its) = its else { return };
                        (kept_of(computer), Some(its.id))
                    }
                };
                let value = self.rules.to_keep(&what);
                turn.orders.push(Order::Keep { key, about, value });
            }
            // Which computer it was is nobody's business in a record.
            Wants::Note(_, unexpected) => turn.orders.push(Order::Note(unexpected.to_string())),
        }
    }

    /// Gives an event to the installing. After an installation every list is read anew: it counts for all computers, and what one of
    /// them has said before the phone has heard of the installation says nothing about it.
    fn installs(&mut self, event: OfSheet, facts: &Facts, now: Now, orders: &mut Orders) {
        self.is_news = true;
        let numbers = &mut self.numbers;
        let mut turn = Turn {
            facts,
            now,
            numbers,
            orders,
        };
        if self.installing.tells(event, &mut turn) {
            for its in facts.computers.iter() {
                self.tells(Its::MustRead(its.key.clone()), facts, now, orders);
            }
        }
    }

    // The facts

    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        self.meets_the_computers(facts, now, orders);
        if !self.has_begun {
            return;
        }
        let told: Vec<Told> = facts.computers.iter().map(told_of).collect();
        if told != self.told {
            self.says_who_is_paired(told, facts, now, orders);
        }
        let named = names_in(facts);
        if named != self.named {
            self.named = named.clone();
            self.tells(Its::Names(named), facts, now, orders);
        }
        let signing = Installing::signing(facts);
        let before = std::mem::replace(&mut self.signing, signing.clone());
        for its in signing.into_iter().filter(|its| !before.contains(its)) {
            self.installs(its, facts, now, orders);
        }
        for its in facts.computers.iter() {
            self.hears_of_a_session(its, facts, now, orders);
        }
        let is_seen = self.page.is_some() && facts.in_front;
        if self.is_seen != is_seen {
            self.is_seen = is_seen;
            let event = if is_seen { Its::Opens } else { Its::Closes };
            self.tells(event, facts, now, orders);
            self.pictures.is_seen(
                is_seen,
                &mut Turn {
                    facts,
                    now,
                    numbers: &mut self.numbers,
                    orders,
                },
            );
        }
    }

    /// Asks for what was kept: first for all of it, and later for that of a computer which has been paired.
    fn meets_the_computers(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        let ids = self.computers.iter().map(|known| known.id);
        if !ids.eq(facts.computers.iter().map(|its| its.id)) {
            let mut old = std::mem::take(&mut self.computers);
            old.retain(|known| facts.computer(known.id).is_some());
            if self.has_begun {
                // One that was paired anew has the same key and another number. What it said before is gone, so the rules hear first
                // that it isn't there.
                let stay = old.iter().filter_map(|known| facts.computer(known.id));
                let stay: Vec<Told> = stay.map(told_of).collect();
                if stay.len() < self.told.len() {
                    self.says_who_is_paired(stay, facts, now, orders);
                }
            }
            for its in facts.computers.iter() {
                let known = old.iter().position(|known| known.id == its.id);
                let known = known.map(|at| old.swap_remove(at));
                self.computers.push(known.unwrap_or_else(|| {
                    let key = kept_of(&its.key);
                    if !self.has_begun {
                        self.waits_for.push(key.clone());
                    }
                    orders.push(Order::Find(key));
                    Known {
                        id: its.id,
                        key: its.key.clone(),
                        session: None,
                        is_told: false,
                        offers: None,
                    }
                }));
            }
        }
    }

    fn says_who_is_paired(
        &mut self,
        told: Vec<Told>,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        self.told.clone_from(&told);
        let names = Installing::computers(&told);
        self.tells(Its::Computers(told), facts, now, orders);
        self.installs(names, facts, now, orders);
    }

    /// **A session counts from the moment when the computer has said whether it tells what is installed.** In the first seconds, while
    /// its services start, it refuses everything, and the page would say that this phone isn't told.
    fn hears_of_a_session(&mut self, its: &Computer, facts: &Facts, now: Now, orders: &mut Orders) {
        let known = self.computers.iter_mut().find(|known| known.id == its.id);
        let Some(known) = known else { return };
        let key = known.key.clone();
        let name = || key.as_str().to_owned();
        if known.session != its.session {
            let before = std::mem::replace(&mut known.session, its.session);
            let was_told = std::mem::take(&mut known.is_told);
            known.offers = None;
            if let Some(before) = before {
                for lost in self.installing.lost_with(before) {
                    self.installs(lost, facts, now, orders);
                }
            }
            if was_told {
                self.tells(Its::SessionDown(key.clone()), facts, now, orders);
                self.installs(OfSheet::Connected(name(), false), facts, now, orders);
            }
        }
        let known = self.computers.iter_mut().find(|known| known.id == its.id);
        let Some(known) = known.filter(|known| known.session.is_some()) else {
            return;
        };
        let is_ready = its.offers.of(ENTORHINAL, INSTALLED) != Offer::NotKnownYet;
        let is_new = is_ready && !known.is_told;
        known.is_told |= is_ready;
        let offers = offers_of(its).filter(|offers| known.is_told && known.offers != Some(*offers));
        known.offers = offers.or(known.offers);
        if is_new {
            self.tells(Its::SessionUp(key.clone()), facts, now, orders);
            self.installs(OfSheet::Connected(name(), true), facts, now, orders);
        }
        if let Some(offers) = offers {
            self.tells(Its::Offers(key.clone(), offers), facts, now, orders);
        }
    }

    // The storage

    fn hears_what_was_kept(
        &mut self,
        key: Key,
        value: Option<Vec<u8>>,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        if let Some(digest) = pictures::digest_in(&key) {
            let digest = digest.into();
            let numbers = &mut self.numbers;
            let mut turn = Turn {
                facts,
                now,
                numbers,
                orders,
            };
            return self.pictures.found(&digest, value, &mut turn);
        }
        if let Some(request) = installing::signed_in(&key) {
            let kept = value.and_then(|value| String::from_utf8(value).ok());
            let its = OfSheet::FoundSigned(request.to_owned(), kept.map(RecordText));
            return self.installs(its, facts, now, orders);
        }
        self.waits_for.retain(|its| *its != key);
        self.found.extend(value.map(|value| (key, value)));
        if !self.has_begun && self.waits_for.is_empty() {
            self.has_begun = true;
            let records = self
                .found
                .iter()
                .position(|(key, _)| *key == installing::kept());
            let records = records.map(|at| self.found.swap_remove(at).1);
            let numbers = &mut self.numbers;
            let mut turn = Turn {
                facts,
                now,
                numbers,
                orders,
            };
            self.installing.begins(records.as_deref(), &mut turn);
            self.looks_around(facts, now, orders);
        }
        if self.has_begun {
            for (key, value) in std::mem::take(&mut self.found) {
                if let Some(what) = self.what_is(&key) {
                    self.is_news |= self.rules.restore(&what, &value);
                }
            }
        }
    }

    /// `None` for a computer that was unpaired meanwhile.
    fn what_is(&self, key: &Key) -> Option<Kept> {
        if *key == kept_public() {
            return Some(Kept::Public);
        }
        let mut computers = self.computers.iter();
        let its = computers.find(|known| kept_of(&known.key) == *key)?;
        Some(Kept::Computer(its.key.clone()))
    }

    // The person

    fn opened(
        &mut self,
        number: PageNumber,
        open: OpenCatalog,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        // It reaches the rules also before what was kept is there: it only says what of the list is to be seen.
        self.tells(Its::Looks(open.view), facts, now, orders);
        self.installing.opens(open.sheet);
        self.page = Some(Opened {
            number,
            package: open.package,
            in_sight: Vec::new(),
            made: Made {
                list: Arc::new(self.rules.list()),
                package: None,
                sheet: None,
                text: None,
                fonsos: Vec::new(),
            },
            portraits: Vec::new(),
            shown: None,
        });
        self.looks_around(facts, now, orders);
    }

    /// The sheet with which the page was opened waits until everything has begun.
    fn opens_the_sheet(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        if self.has_begun
            && self.page.is_some()
            && let Some(asked) = self.installing.waiting()
        {
            self.installs(OfSheet::Open(asked), facts, now, orders);
        }
    }

    /// Nobody looks any more. A request that has left goes on.
    fn closed(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        self.page = None;
        if std::mem::take(&mut self.is_seen) {
            self.tells(Its::Closes, facts, now, orders);
        }
        self.installing.opens(None);
        self.installs(OfSheet::Close, facts, now, orders);
        self.pictures.closes(&mut Turn {
            facts,
            now,
            numbers: &mut self.numbers,
            orders,
        });
    }

    fn input(&mut self, input: OnCatalog, facts: &Facts, now: Now, orders: &mut Orders) {
        let its = match input {
            OnCatalog::Looks(view) => {
                return self.tells(Its::Looks(view), facts, now, orders);
            }
            OnCatalog::TapSwitch { seen, on } => {
                return self.tells(Its::TapSwitch { seen, on }, facts, now, orders);
            }
            OnCatalog::TryAgain => {
                self.pictures.tries_again(&mut Turn {
                    facts,
                    now,
                    numbers: &mut self.numbers,
                    orders,
                });
                return self.tells(Its::TryAgain, facts, now, orders);
            }
            OnCatalog::InSight { packages: mut rows } => {
                rows.truncate(IN_SIGHT);
                if let Some(page) = &mut self.page {
                    page.in_sight = rows;
                }
                self.is_news = true;
                return;
            }
            OnCatalog::OpenPackage(package) => return self.shows_package(Some(package)),
            OnCatalog::ClosePackage => return self.shows_package(None),
            OnCatalog::Review(asked) => {
                // Everything has begun long before anybody can tap, or else it waits.
                self.installing.opens(Some(asked));
                return self.opens_the_sheet(facts, now, orders);
            }
            OnCatalog::CloseSheet => {
                self.installing.opens(None);
                OfSheet::Close
            }
            OnCatalog::Yes(drawn) => OfSheet::Yes(phone_install::Yes {
                version: drawn.version,
                choices: drawn.choices,
                review: drawn.review,
                digest: drawn.digest,
                key: self.random.key(),
            }),
            OnCatalog::Choose {
                version,
                list,
                choice,
                on,
            } => OfSheet::Choose {
                version,
                list,
                choice,
                on,
            },
            OnCatalog::RowsWereRead(id) => OfSheet::RowsWereRead(id),
            OnCatalog::TickAccess {
                version,
                package,
                on,
            } => OfSheet::TickAccess {
                version,
                package,
                on,
            },
            OnCatalog::ReadTicksAgain => OfSheet::ReadTicksAgain,
            OnCatalog::CheckAgain => OfSheet::CheckAgain,
            OnCatalog::OpenSource { version, package } => OfSheet::OpenSource { version, package },
            OnCatalog::OpenFiles { version, package } => OfSheet::OpenFiles { version, package },
            OnCatalog::ReadAgain => OfSheet::ReadAgain,
            OnCatalog::CloseText => OfSheet::CloseText,
        };
        self.installs(its, facts, now, orders);
    }

    fn shows_package(&mut self, package: Option<PackageId>) {
        if let Some(page) = &mut self.page {
            page.package = package;
            self.is_news = true;
        }
    }

    // The answers

    fn ended(
        &mut self,
        number: Number,
        result: Result<Vec<u8>, Failure>,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        match self.numbers.take(number) {
            Some(Ordered::Reading(ask)) => {
                let reading = self.readings.iter().position(|(its, ..)| *its == ask);
                let reading = reading.map(|at| self.readings.swap_remove(at));
                self.tells(Its::Heard(ask, came(result)), facts, now, orders);
                if let Some((_, computer, asked)) = reading
                    && let Some(installed) = self.installed_at(&computer, asked)
                {
                    self.installs(OfSheet::Installed(installed), facts, now, orders);
                }
            }
            Some(Ordered::Question(id)) => {
                if let Some(its) = self.installing.answered(id, result, facts, now) {
                    self.installs(its, facts, now, orders);
                }
            }
            _ => {}
        }
    }

    /// What this computer has of the packages that somebody has asked for, if that's how it is now. `asked` is the moment when its list was
    /// asked for: one from before an installation says nothing about it.
    fn installed_at(&self, computer: &ComputerKey, asked: Millis) -> Option<Installed> {
        let mut packages = Vec::new();
        let about: Vec<PackageId> = self.installing.about().iter().map(package_of).collect();
        for id in &about {
            let page = self.rules.package(id);
            let Some(page) = page else { continue };
            let its = page
                .computers
                .iter()
                .find(|its| its.computer.key == *computer)?;
            // It has sent something that nobody can read, or the next reading is due already.
            if its.seen != Seen::Now {
                return None;
            }
            packages.extend(held_there(id, its));
        }
        // Also when it has none of them: one that was there can be gone.
        (!about.is_empty()).then(|| Installed {
            computer: computer.as_str().to_owned(),
            asked,
            packages,
        })
    }

    fn tapped(
        &mut self,
        number: Number,
        end: TapEnd,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        match self.numbers.take(number) {
            Some(Ordered::Switch(id)) => {
                let end = match end {
                    TapEnd::Done(body) => SwitchEnd::Answer(Body(body)),
                    TapEnd::Refused { code, .. } => SwitchEnd::Refused(code),
                    TapEnd::NotSent | TapEnd::NotStored { .. } => SwitchEnd::NotSent,
                    TapEnd::MayHaveRun => SwitchEnd::NotKnown,
                };
                self.tells(Its::SwitchEnded(id, end), facts, now, orders);
            }
            Some(Ordered::Request(id)) => {
                self.installs(installing::ended(id, end), facts, now, orders);
            }
            _ => {}
        }
    }

    // The page

    /// What the rules have to show now. The list and what hasn't changed stay the same pieces.
    fn makes(&self, package: Option<&PackageId>, before: &Made) -> Made {
        fn keep<T: PartialEq>(before: Option<&Arc<T>>, now: Option<T>) -> Option<Arc<T>> {
            let now = now?;
            let same = before.filter(|before| ***before == now);
            Some(same.cloned().unwrap_or_else(|| Arc::new(now)))
        }
        let list = keep(Some(&before.list), Some(self.rules.list()));
        let package = package.map(|id| {
            let its = self.rules.package(id);
            let kind = PackageKind::from_word(&id.kind);
            let under_way = self.installing.under_way();
            PackagePage {
                id: id.clone(),
                review: its.as_ref().and_then(review_of),
                approvals: its.as_ref().map(approvals_of).unwrap_or_default(),
                under_way: under_way
                    .filter(|request| request.is_about(&kind, &id.name, None))
                    .collect(),
                its,
            }
        });
        let package = keep(before.package.as_ref(), package);
        let sheet = keep(before.sheet.as_ref(), self.installing.page());
        Made {
            list: list.unwrap_or_else(|| before.list.clone()),
            text: self.installing.text(sheet.as_deref()),
            fonsos: fonsos_on(package.as_deref(), sheet.as_deref()),
            package,
            sheet,
        }
    }

    /// The page goes behind everything else, whole, if it's another one than before.
    fn shows(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        let Some(mut page) = self.page.take() else {
            return;
        };
        if std::mem::take(&mut self.is_news) {
            page.made = self.makes(page.package.as_ref(), &page.made);
            let pictures = pictures_in(&page);
            self.pictures.wants(
                pictures,
                &mut Turn {
                    facts,
                    now,
                    numbers: &mut self.numbers,
                    orders,
                },
            );
        }
        let made = &page.made;
        let portraits: Vec<Portrait> = made.fonsos.iter().map(portrait).collect();
        if portraits != page.portraits {
            page.portraits.clone_from(&portraits);
            orders.push(Order::Portraits(page.number, portraits));
        }
        let faces = made.fonsos.iter();
        let computers = facts.computers.iter();
        let new = CatalogPage {
            list: made.list.clone(),
            package: made.package.clone(),
            sheet: made.sheet.clone(),
            text: made.text.clone(),
            pictures: self.pictures.shown().collect(),
            faces: faces
                .map(|fonso| (fonso.clone(), facts.face(&portrait(fonso))))
                .collect(),
            computers: computers
                .map(|its| (its.key.clone(), its.name.clone()))
                .collect(),
        };
        if page.shown.as_ref() != Some(&new) {
            page.shown = Some(new.clone());
            orders.push(Order::Shows(page.number, new));
        }
        self.page = Some(page);
    }
}

/// The digests of the pictures that are to be seen: first that of the open package, then those of the rows, each once.
fn pictures_in(page: &Opened) -> Vec<Arc<str>> {
    let package = page.made.package.as_ref();
    let package = package.and_then(|package| package.its.as_ref()?.row.picture.clone());
    let rows = page.made.list.rows.iter();
    let rows = rows.filter(|row| page.in_sight.contains(&row.id));
    let mut all: Vec<Arc<str>> = Vec::new();
    for picture in package
        .into_iter()
        .chain(rows.filter_map(|row| row.picture.clone()))
    {
        if !all.contains(&picture) {
            all.push(picture);
        }
    }
    all
}

fn session_of(facts: &Facts, computer: &ComputerKey) -> Option<Session> {
    facts.computer_with_key(computer)?.session
}

/// The change of the switch. A computer without a group refuses the name of one, also an empty one.
fn switches(change: &SwitchChange, key: &str) -> Call {
    let mut params = json!({
        "on": change.on, "expect_log_position": change.position, "request_key": key,
    });
    if let Some(fleet) = &change.fleet {
        params["expect_fleet"] = json!(&**fleet);
    }
    Call {
        service: ENTORHINAL,
        operation: SWITCH,
        params: params.to_string(),
    }
}

impl Feature for Catalog {
    const NAME: &'static str = "catalog";
    const CHANGES: &'static [(&'static str, &'static str)] =
        &[(ENTORHINAL, SWITCH), (ENTORHINAL, APPLY)];
    // The public list with some hundred bytes for each package, that of each computer, and the pictures that were seen last.
    const KEEPS: usize = 8 * 1_000 * 1_000;
    // What installations allow for good, signed, and beside it the records, each of about a kilobyte. Hardly anybody has two that aren't
    // over.
    const LASTS: usize = phone_install::SIGNED_ROOM + 64 * 1_024;
    const FETCHES: bool = true;
    type Open = OpenCatalog;
    type Input = OnCatalog;
    type Page = CatalogPage;

    /// `random` is for the names of the requests: a computer does nothing for one that it has heard before.
    fn new(random: Random) -> Self {
        Self {
            rules: Rules::new(),
            installing: Installing::default(),
            pictures: Pictures::default(),
            random,
            numbers: Numbers::default(),
            waits_for: Vec::new(),
            found: Vec::new(),
            has_begun: false,
            computers: Vec::new(),
            told: Vec::new(),
            named: Names::default(),
            signing: Vec::new(),
            readings: Vec::new(),
            page: None,
            is_seen: false,
            is_news: false,
        }
    }

    fn hears(
        &mut self,
        event: Event<OpenCatalog, OnCatalog>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut all = Vec::new();
        let orders = &mut all;
        if !self.has_begun && self.waits_for.is_empty() {
            for key in [installing::kept(), kept_public()] {
                self.waits_for.push(key.clone());
                orders.push(Order::Find(key));
            }
        }
        if let Event::Closed(_) = event {
            // First of all, or the new facts could still lead to a question.
            self.closed(facts, now, orders);
        }
        self.looks_around(facts, now, orders);
        match event {
            Event::Opened(number, open) => self.opened(number, open, facts, now, orders),
            Event::Input(_, input) => self.input(input, facts, now, orders),
            Event::Answered(number, result) => self.ended(number, result, facts, now, orders),
            Event::Frame(number, body) => {
                if let Some(Ordered::Watch(id)) = self.numbers.get(number) {
                    let its = Its::Noticed(*id, Body(body));
                    self.tells(its, facts, now, orders);
                }
            }
            Event::WatchEnded(number, _) => {
                if let Some(Ordered::Watch(id)) = self.numbers.take(number) {
                    self.tells(Its::WatchEnded(id), facts, now, orders);
                }
            }
            Event::Fetched(number, result) => match self.numbers.take(number) {
                Some(Ordered::Page(id)) => {
                    let got = match result {
                        Ok(got) => Got::Answer(got.status, Body(got.body)),
                        Err(_) => Got::NoAnswer,
                    };
                    self.tells(Its::Fetched(id, got), facts, now, orders);
                }
                Some(Ordered::Picture(digest)) => {
                    self.pictures.fetched(
                        &digest,
                        result,
                        &mut Turn {
                            facts,
                            now,
                            numbers: &mut self.numbers,
                            orders,
                        },
                    );
                }
                _ => {}
            },
            Event::Tapped(number, end) => self.tapped(number, end, facts, now, orders),
            Event::Found(key, value) => {
                self.hears_what_was_kept(key, value.value(), facts, now, orders)
            }
            Event::Wakes => {
                self.tells(Its::Tick, facts, now, orders);
                self.installs(OfSheet::Tick, facts, now, orders);
                self.pictures.wakes(&mut Turn {
                    facts,
                    now,
                    numbers: &mut self.numbers,
                    orders,
                });
            }
            Event::Signed(number, end) => {
                if let Some(Ordered::Sign(id)) = self.numbers.take(number) {
                    self.installs(OfSheet::Signed(id, end), facts, now, orders);
                }
            }
            // Nothing here is secret. A yes leaves in the moment in which it's given or signed, and a signature that is still wanted then
            // ends right behind this by itself.
            Event::Facts
            | Event::Closed(_)
            | Event::Locked
            | Event::WatchStands(_)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::DepositKey(..) => {}
        }
        self.opens_the_sheet(facts, now, orders);
        self.shows(facts, now, orders);
        all
    }

    fn wake_at(&self) -> Option<Millis> {
        let all = [
            self.rules.wake_at(),
            self.installing.wake_at(),
            self.pictures.wake_at(),
        ];
        all.into_iter().flatten().min()
    }
}
