//! The features: pages that the core carries without knowing them. It holds a box of them, and none of its files names one.
//!
//! What a feature is stands in `phone-feature`. **What that crate promises to every feature is kept here and in no feature.**
//!
//! | From | To | Rule | In |
//! |---|---|---|---|
//! | the lists, the sessions, the signers, the app | every feature | as one shared piece of facts, and an event when something in it has changed | [`joined`], [`knows`](Features::knows) |
//! | a screen | the feature of its page | only for the number that is open | [`opens`](Features::opens), [`input`](Features::input) |
//! | a feature's question or watch | driver | in a session that lives, when there's a place | [`places`] |
//! | driver: an answer, a notice, an end | the feature | by a number that is never used twice | [`places`] |
//! | the end of a session | whoever waited for something in it | after the facts have changed | [`knows`](Features::knows) |
//! | what a feature fetches from the public catalog | driver | only by a feature that may, three at the same time | [`web`] |
//! | the computer whose rules of Service Connections a page shows | the permissions | only one, that of the uppermost page first | [`wants_rules_of`](Features::wants_rules_of) |
//! | the pictures of the open pages | the Fonsos' pictures | the uppermost page first. They come back in the facts | [`portraits`](Features::portraits) |
//! | driver: a word of a computer, or none for ten seconds | the keeper of the connections | as from a chat | [`places`] |
//! | a tap | `phone_changes`, through [`Doing`](crate::doing::Doing) | only a change that the feature has named, and behind what it keeps for that | [`joined`] |
//! | a signature, or a check of the person | Android, as for the yes to a card | only for the page that is seen, and never two prompts at once | [`joined`] |
//! | a computer whose vault has to hear the phone's keys again | the signers | one registration for everybody who asks at once. The end of the session is its end | [`seals`] |
//! | the key for a seal | the storage | only for the feature that may, and only while its page lies uppermost | [`seals`] |
//! | a hire | `phone_changes`, through [`Doing`](crate::doing::Doing) | written down with all its words first. How it stands comes back in the facts of all | [`joined`] |
//! | the room whose page is open | the facts of all | the same piece as long as nothing in it has changed. A feature can have it read once more | [`joined`] |
//! | a page of Android's: a passkey, a new file, a chosen one | Android | as for a signature, but its end always comes, also when nobody waits for it any more | [`joined`] |
//! | what is kept | the storage | within the feature's limit. What lasts is held here, too, so nobody waits for it | [`kept`] |
//! | what waits for the person at a feature | the bell | only when the feature gives another list | [`take_waits`](Features::take_waits) |
//! | a card that has its own page | the feature that takes its kind | the screens open that page. Only the card's name goes along | [`of_a_card`](Features::of_a_card) |
//! | something small that a computer only has to hear some time | `phone_changes`, through [`Doing`](crate::doing::Doing) | only [a few kinds](phone_feature::may_be_ordered), and none while the person signs out. How one about a notice stands comes back in the facts of all | [`joined`] |
//! | what a computer's list of notices has | the alerts on the phone's screen | only while the page is open and the app is in front | [`joined`] |
//! | what one feature knows and the whole app needs | the facts of all, and the screens with the app's state | only a kind that is its own | [`joined`] |
//! | a page | the screens | whole, and only the newest one | [`take_page`](Features::take_page) |
//!
//! While the person signs out, questions and watches wait here, and taps and signatures end at once. When the core has to begin with
//! an empty `sent.db`, it begins with a new box, too: the old features know things of an account that is over.
//!
//! **A feature that never comes to an end would hold up everybody.** So one moment has a limit of events, and a moment that a feature
//! names again and again counts as a second later.

mod joined;
mod kept;
mod places;
mod presence;
mod said;
mod seals;
mod speech;
mod web;

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

use phone_approval::{Checked, SignEnd};
use phone_chat::Life;
use phone_feature::{
    AllTold, AndroidEnd, AndroidKind, AskAndroid, Boxed, Call as Its, Change, CheckFor, ComputerId,
    DepositSecret, Event, Facts, Failure, Fetched, Found, GoTo, HireRequest, Key, MessageWords,
    Number, Offer, Order, Owed, PageNumber, Parcel, Place, Portrait, RoomId, SavedReset,
    SawNotices, Sentence, Session, SpokenField, Tap, TapEnd, TapGrant, Waits, may_be_ordered,
};
use phone_store::{KeptOfFeature, SealedOfFeature, Zeroizing};
use phone_views::{ApprovalKey, ComputerKey, Millis, Now, WaitsKey};
use phone_wire::operations::{Kind, kind_of};

use crate::calls::Call;
use crate::chatting::ChatReport;
use crate::driver::{Announced, Order as ForDriver, WebNumber};
pub(crate) use joined::signed;
pub(crate) use kept::{FeatureJob, FeatureStored, work as store};
use places::{Places, Rank, Wanted};
pub use said::OnFeature;
use seals::Seals;
use web::Web;

/// Makes the features of a new core, each once. An app without features gives an empty list.
pub type MakeFeatures = Arc<dyn Fn() -> Vec<Boxed> + Send + Sync>;

/// One moment has no more events than this. In a feature that is well it's a handful.
const AT_ONCE: usize = 10_000;

/// A moment that was due already and is named again comes so long after the last one.
const AGAIN: Millis = 1_000;

/// Something for the rest of the core.
pub(super) enum Does {
    AskApprovalKeyAgain(ComputerKey),
    ReadVaultHold(ComputerKey),
    Order(ForDriver),
    /// Whether a computer has said something, for the keeper of the connections.
    Life(Life),
    ResetIsRead(SavedReset),
    /// A hire. While the person signs out it's only said that it hasn't left.
    Hire(HireRequest, bool),
    HireAgain(String),
    HireSeen(String),
    Owes(ComputerId, Owed),
    SawNotices(SawNotices),
    ReadsRoom(RoomId, u64),
    ReadsWork(phone_feature::FonsoId, phone_feature::WorkKey),
    ReviewSeen(Arc<phone_views::ReviewSeen>),
    Job(FeatureJob),
    /// With a number that is never used twice.
    Tap(u64, &'static str, Tap, bool),
    WithdrawTap(u64),
    Sign(u64, Vec<u8>, Sentence),
    SignByTap(u64, ComputerId, Session, TapGrant),
    /// Whether it's the person, for a feature.
    Check(u64, CheckFor),
    /// One of Android's own pages, for a feature. **Its end has to come in any case,** with [`Features::has_ended`].
    Android(u64, AskAndroid),
    /// Nobody wants this signature or this check any more, or this page of Android's has to close.
    EndPrompt(u64),
    /// Tell the vault of this computer the phone's keys once more. The end comes with [`Features::registered`].
    Register(ComputerId),
    /// Read the key for a seal. It comes with [`Features::has_the_deposit_key`].
    DepositKey(u64),
    GoTo(GoTo),
    /// The permissions of this computer may be others now, and somebody can be looking at them.
    PermissionsMayDiffer(ComputerKey),
    /// This feature wants its page opened, with that.
    Calls(&'static str, Parcel),
    Note(&'static str, String),
    /// What waits of this feature's page isn't needed any more.
    ForgetPage(&'static str),
    DropSpeech(Vec<crate::voicing::Place>),
}

fn ordered(order: crate::chatting::ChatOrder) -> Does {
    Does::Order(ForDriver::Feature(order))
}

/// A prompt of Android's for a feature.
#[derive(Clone, Copy)]
struct Prompted {
    feature: usize,
    number: Number,
    what: PromptKind,
}

#[derive(Clone, Copy, PartialEq)]
enum PromptKind {
    Sign,
    /// It asks only who the person is, and signs nothing.
    Check,
    Android(AndroidKind),
}

impl Prompted {
    /// Its end without a yes.
    fn cancelled(self) -> places::For {
        let end = match self.what {
            PromptKind::Check => Event::Checked(self.number, Checked::Cancelled),
            PromptKind::Sign => Event::Signed(self.number, SignEnd::Cancelled),
            PromptKind::Android(_) => Event::Android(self.number, AndroidEnd::Cancelled),
        };
        (self.feature, end)
    }

    /// It can have done something before it's closed, so only Android knows how it has ended.
    fn has_its_own_end(&self) -> bool {
        matches!(self.what, PromptKind::Android(_))
    }
}

/// The page of a feature, for the screens.
struct Page {
    number: PageNumber,
    newest: Option<Parcel>,
    /// The pictures that it shows.
    portraits: Vec<Portrait>,
    speech: Vec<SpokenField>,
    /// It shows how far the rules of this computer are.
    rules_of: Option<ComputerKey>,
    approval_key_front: Option<(ComputerKey, approval_standing::Front)>,
    /// It has ended by itself, and the screens have to hear of it.
    is_over: bool,
    is_news: bool,
}

/// What is kept for longer than a version of the app, by its key.
type Lasting = BTreeMap<String, (Option<ComputerKey>, Vec<u8>)>;

/// The same for what is kept sealed. Without a value the seal is broken.
type Sealed = BTreeMap<String, (Option<ComputerKey>, Option<Zeroizing<Vec<u8>>>)>;

struct One {
    its: Boxed,
    page: Option<Page>,
    lasting: Lasting,
    sealed: Sealed,
    /// What it wants to know of that and can't yet, because the store's key isn't open.
    finds: Vec<Key>,
    waits: Arc<[Waits<Parcel>]>,
    /// When it has last heard that a moment has come.
    woken: Option<Millis>,
}

fn outbox_computer(
    it: &phone_feature::Computer,
) -> (
    phone_feature::ComputerId,
    &ComputerKey,
    &str,
    Option<&str>,
    Option<&str>,
) {
    (
        it.id,
        &it.key,
        &it.name.name,
        it.machine.as_deref(),
        it.vault.as_deref(),
    )
}

/// See the head of this module.
pub(crate) struct Features {
    make: MakeFeatures,
    all: Vec<One>,
    /// The storage is open. Nobody hears anything before that.
    has_begun: bool,
    facts: Arc<Facts>,
    outbox_facts: Option<Arc<Facts>>,
    outbox_words: phone_feature::causes::outbox::Words,
    on_top: Option<PageNumber>,
    forms_restored: bool,
    /// What the open pages show, the uppermost one first.
    portraits: Vec<Portrait>,
    /// What the computers let the phone do, by their sessions.
    offers: BTreeMap<Session, Announced>,
    wakes_sleeping: BTreeSet<Session>,
    extras: BTreeMap<Session, phone_wire::services::Extras>,
    /// Rises with each word about them, so that nobody has to compare whole lists.
    offers_revision: u64,
    /// The person is signing out.
    is_held: bool,
    /// How many events this moment has had.
    heard: usize,
    places: Places,
    web: Web,
    events: VecDeque<places::For>,
    /// Whose tap or prompt each of these numbers is.
    taps: BTreeMap<u64, (usize, Number)>,
    one_attempt_taps: BTreeSet<u64>,
    presence: presence::Presence,
    prompts: BTreeMap<u64, Prompted>,
    seals: Seals,
    /// The store's key is open, and with it what is sealed.
    is_unsealed: bool,
    /// What the bell shows of the features. `None` before it has heard anything of this box.
    in_the_bell: Option<Vec<WaitsKey>>,
    waits_may_differ: bool,
    last: u64,
    revision: u64,
    does: Vec<Does>,
}

impl Features {
    pub fn new(make: MakeFeatures) -> Self {
        let mut features = Self {
            make,
            all: Vec::new(),
            has_begun: false,
            facts: Arc::default(),
            outbox_facts: None,
            outbox_words: Default::default(),
            on_top: None,
            forms_restored: false,
            portraits: Vec::new(),
            offers: BTreeMap::new(),
            wakes_sleeping: BTreeSet::new(),
            extras: BTreeMap::new(),
            offers_revision: 0,
            is_held: false,
            heard: 0,
            places: Places::default(),
            web: Web::default(),
            events: VecDeque::new(),
            taps: BTreeMap::new(),
            one_attempt_taps: BTreeSet::new(),
            presence: presence::Presence::default(),
            prompts: BTreeMap::new(),
            seals: Seals::default(),
            is_unsealed: false,
            in_the_bell: None,
            waits_may_differ: true,
            last: 0,
            revision: 0,
            does: Vec::new(),
        };
        features.fills_the_box();
        features
    }

    fn fills_the_box(&mut self) {
        let all = (self.make)().into_iter();
        let one = |its| One {
            its,
            page: None,
            lasting: Lasting::new(),
            sealed: Sealed::new(),
            finds: Vec::new(),
            waits: Arc::default(),
            woken: None,
        };
        self.all = all.map(one).collect();
    }

    /// Without features, or before the storage is open, nothing has to be worked out for them.
    pub fn need_nothing(&self) -> bool {
        self.all.is_empty() || !self.has_begun
    }

    /// The storage is open, and this has lasted since the last core.
    pub fn begin(&mut self, kept: Vec<KeptOfFeature>) {
        self.has_begun = true;
        for one in kept {
            // One of a feature that is gone finds nobody.
            if let Some(its) = self.at(&one.feature) {
                let value = (one.computer, one.value);
                self.all[its].lasting.insert(one.key, value);
            }
        }
        self.tells_all_of_the_facts();
    }

    /// The store's key is open, and this was kept sealed. When it's opened once more, what is known here is newer.
    pub fn unseal(&mut self, kept: Vec<SealedOfFeature>) {
        if std::mem::replace(&mut self.is_unsealed, true) {
            return;
        }
        for one in kept {
            if let Some(its) = self.at(&one.feature) {
                self.all[its]
                    .sealed
                    .insert(one.key, (one.computer, one.value));
            }
        }
        for at in 0..self.all.len() {
            for key in std::mem::take(&mut self.all[at].finds) {
                self.finds_sealed(at, key);
            }
        }
    }

    /// Everything so far was about an account that is over.
    pub fn begin_anew(&mut self) {
        let orders = self.places.forgets_all();
        self.does.extend(orders.into_iter().map(ordered));
        let web = self.web.forgets_all();
        self.does.extend(web.into_iter().map(Does::Order));
        self.does
            .extend(self.prompts.keys().map(|number| Does::EndPrompt(*number)));
        let pages = self.all.iter_mut().map(|one| one.page.take());
        let pages: Vec<_> = pages.collect();
        self.fills_the_box();
        for (one, page) in self.all.iter_mut().zip(pages) {
            one.page = page.map(|page| Page {
                newest: None,
                portraits: Vec::new(),
                speech: Vec::new(),
                rules_of: None,
                is_over: true,
                is_news: true,
                ..page
            });
        }
        self.events.clear();
        // A tap that is out goes on. Nobody waits for its end any more.
        self.taps.clear();
        self.one_attempt_taps.clear();
        self.presence = presence::Presence::after_store_replacement();
        self.prompts.clear();
        self.seals = Seals::default();
        self.is_unsealed = false;
        (self.in_the_bell, self.waits_may_differ) = (None, true);
        self.on_top = None;
        self.does
            .retain(|order| !matches!(order, Does::ReviewSeen(_)));
        let facts = Arc::make_mut(&mut self.facts);
        facts.told = AllTold::default();
        facts.open_review = None;
        facts.question_review = None;
        facts.open_question_document = None;
        self.shows_other_portraits();
        self.tells_all_of_the_facts();
    }

    fn at(&self, name: &str) -> Option<usize> {
        self.all.iter().position(|one| one.its.name == name)
    }

    fn of_page(&self, number: PageNumber) -> Option<usize> {
        self.all.iter().position(|one| one.has_open(number))
    }

    // What everybody hears

    fn tells_all_of_the_facts(&mut self) {
        let all = 0..self.all.len();
        self.events.extend(all.map(|at| (at, Event::Facts)));
    }

    pub fn facts(&self) -> &Facts {
        &self.facts
    }

    pub fn outbox_words(
        &mut self,
        language: phone_feature::causes::Language,
        is_offline: bool,
    ) -> phone_feature::causes::outbox::Words {
        let names_changed = self.outbox_facts.as_ref().is_none_or(|old| {
            !Arc::ptr_eq(old, &self.facts)
                && (!Arc::ptr_eq(&old.fonsos, &self.facts.fonsos)
                    || !old.computers.iter().map(outbox_computer).eq(self
                        .facts
                        .computers
                        .iter()
                        .map(outbox_computer)))
        });
        let models = self
            .all
            .iter()
            .find_map(|feature| feature.its.outbox_model_names());
        if names_changed {
            self.outbox_words = phone_feature::causes::outbox_words(
                &self.facts,
                models.cloned().unwrap_or_default(),
                is_offline,
            );
        } else if let Some(models) = models {
            self.outbox_words.models = models.clone();
        } else if !self.outbox_words.models.is_empty() {
            self.outbox_words.models = Arc::default();
        }
        self.outbox_facts = Some(self.facts.clone());
        self.outbox_words.language = language;
        self.outbox_words.is_offline = is_offline;
        self.outbox_words.clone()
    }

    /// The page of a feature that lies uppermost.
    pub fn on_top(&self) -> Option<PageNumber> {
        self.on_top
    }

    pub(super) fn approval_key_front(&self) -> Option<(ComputerKey, approval_standing::Front)> {
        use approval_standing::Front;
        let fronts = self.all.iter().filter_map(|one| {
            let page = one.page.as_ref().filter(|page| !page.is_over)?;
            page.approval_key_front.as_ref()
        });
        fronts
            .min_by_key(|(_, front)| !matches!(front, Front::Verify { .. }))
            .cloned()
    }

    /// Whether a page of a feature hides what lies below it. One that [covers only a part of the
    /// chat](phone_feature::Feature::LIES_OVER_THE_CHAT) doesn't.
    pub fn hides_the_chat(&self) -> bool {
        let on_top = self.on_top.and_then(|page| self.of_page(page));
        on_top.is_some_and(|at| !self.all[at].its.lies_over_the_chat)
    }

    pub fn name_of_page(&self, number: PageNumber) -> Option<&'static str> {
        self.of_page(number).map(|at| self.all[at].its.name)
    }

    /// Takes the facts as they are now. Whoever waited for something in a session that is over hears of it behind them.
    pub fn knows(&mut self, facts: Facts) {
        if facts == *self.facts {
            return;
        }
        for one in &mut self.all {
            let is_paired = |key: &ComputerKey| facts.computer_with_key(key).is_some();
            one.lasting
                .retain(|_, (about, _)| about.as_ref().is_none_or(is_paired));
            one.sealed
                .retain(|_, (about, _)| about.as_ref().is_none_or(is_paired));
        }
        self.facts = Arc::new(facts);
        self.tells_all_of_the_facts();
        let lost = self.places.sessions_are(&self.facts);
        self.events.extend(lost);
        self.events.extend(self.seals.sessions_are(&self.facts));
    }

    /// To be said before anything else that a message or the time leads to.
    pub fn begins_a_moment(&mut self) {
        self.heard = 0;
    }

    /// While the person signs out, nothing goes out.
    pub fn are_held(&mut self, is_held: bool) {
        if is_held && !self.is_held {
            self.hold_presence();
        }
        self.is_held = is_held;
    }

    /// The end of a session is the end of what is known of its offers.
    pub fn are_offered(&mut self, session: Session, announced: Announced) {
        if self
            .offers
            .get(&session)
            .is_none_or(|old| old.offers != announced.offers)
        {
            self.offers_revision += 1;
        }
        self.offers.insert(session, announced);
    }

    pub fn offers_revision(&self) -> u64 {
        self.offers_revision
    }

    pub fn offered_in(&self, session: Option<Session>) -> Announced {
        let its = session.and_then(|session| self.announced_in(session));
        its.cloned().unwrap_or_default()
    }

    pub fn announced_in(&self, session: Session) -> Option<&Announced> {
        self.offers.get(&session)
    }

    pub fn service_words(
        &mut self,
        session: Session,
        words: &phone_wire::services::ServiceWords,
    ) -> bool {
        let wakes_sleeping = phone_wire::services::wakes_sleeping(words);
        if wakes_sleeping {
            self.wakes_sleeping.insert(session);
        } else {
            self.wakes_sleeping.remove(&session);
        }
        self.extras
            .insert(session, phone_wire::services::Extras::of(words));
        wakes_sleeping
    }

    pub fn wakes_sleeping(&self, session: Session) -> bool {
        self.wakes_sleeping.contains(&session)
    }

    pub fn extras(&self, session: Option<Session>) -> phone_wire::services::Extras {
        session
            .and_then(|session| self.extras.get(&session).copied())
            .unwrap_or_default()
    }

    /// Keep offers while a paired session exists, even if a feature must temporarily wait to use it.
    /// The driver uses new numbers for new sessions, so an earlier number can't come back.
    pub fn forget_offers_before(&mut self, oldest: Session) {
        self.offers.retain(|session, _| *session >= oldest);
        self.wakes_sleeping.retain(|session| *session >= oldest);
        self.extras.retain(|session, _| *session >= oldest);
    }

    pub fn listed_artifact_is_page(&self, computer: &ComputerKey, id: &str) -> Option<bool> {
        self.all
            .iter()
            .find_map(|feature| feature.its.listed_artifact_is_page(computer, id))
    }

    pub fn words_of_message(&self, page: PageNumber, message: &str) -> Option<MessageWords<'_>> {
        self.all[self.of_page(page)?]
            .its
            .words_of_message(page, message)
    }

    /// The pictures that the open pages show, the uppermost page first.
    pub fn portraits(&self) -> &[Portrait] {
        &self.portraits
    }

    /// The pages, the uppermost one first.
    fn pages(&self) -> impl Iterator<Item = &Page> {
        let is_first = |page: &&Page| self.on_top == Some(page.number);
        let pages = || self.all.iter().filter_map(|one| one.page.as_ref());
        (pages().filter(is_first)).chain(pages().filter(move |page| !is_first(page)))
    }

    /// The computer whose rules of Service Connections an open page shows. A sheet over that page changes nothing about it.
    pub fn wants_rules_of(&self) -> Option<&ComputerKey> {
        let mut open = self.pages().filter(|page| !page.is_over);
        open.find_map(|page| page.rules_of.as_ref())
    }

    fn shows_other_portraits(&mut self) {
        let mut all: Vec<Portrait> = Vec::new();
        for portrait in self.pages().flat_map(|page| &page.portraits) {
            if !all.contains(portrait) {
                all.push(portrait.clone());
            }
        }
        self.portraits = all;
    }

    // The screens

    /// `false` when there's no such feature.
    pub fn opens(&mut self, feature: &str, number: PageNumber, what: Parcel) -> bool {
        let Some(at) = self.at(feature) else {
            return false;
        };
        self.closes_at(at);
        self.all[at].page = Some(Page {
            number,
            newest: None,
            portraits: Vec::new(),
            speech: Vec::new(),
            rules_of: None,
            approval_key_front: None,
            is_over: false,
            is_news: false,
        });
        self.events.push_back((at, Event::Opened(number, what)));
        true
    }

    pub fn input(&mut self, number: PageNumber, what: Parcel) {
        if let Some(at) = self.of_page(number) {
            self.events.push_back((at, Event::Input(number, what)));
        }
    }

    pub fn closes(&mut self, number: PageNumber) {
        if let Some(at) = self.of_page(number) {
            self.closes_at(at);
        }
    }

    pub fn is_on_top(&mut self, page: Option<PageNumber>) {
        match page {
            // The word about a page that is gone by now says nothing about the one that is there.
            Some(number) if self.of_page(number).is_none() => {}
            page => {
                self.on_top = page;
                self.shows_other_portraits();
            }
        }
    }

    fn closes_at(&mut self, at: usize) {
        let one = &mut self.all[at];
        // The last word of a page that has ended isn't needed either.
        self.does.push(Does::ForgetPage(one.its.name));
        let page = one.page.take();
        self.shows_other_portraits();
        if let Some(page) = page.filter(|page| !page.is_over) {
            self.drops_speech(at, page.speech);
            self.has_left(at, page.number);
        }
    }

    fn has_left(&mut self, at: usize, number: PageNumber) {
        self.on_top.take_if(|on_top| *on_top == number);
        self.events.push_back((at, Event::Closed(number)));
        // Nobody says yes to what they don't see any more.
        self.ends_prompts(|its| its.feature == at);
        self.events.extend(self.seals.gives_no_key(Some(at)));
    }

    /// Closes these prompts. A page of Android's own is over only when Android says how it has ended.
    fn ends_prompts(&mut self, is_it: impl Fn(&Prompted) -> bool) {
        for (prompt, _) in self.prompts.iter().filter(|(_, its)| is_it(its)) {
            self.does.push(Does::EndPrompt(*prompt));
        }
        let is_over = |_: &u64, its: &mut Prompted| is_it(its) && !its.has_its_own_end();
        let over = self.prompts.extract_if(.., is_over);
        self.events.extend(over.map(|(_, its)| its.cancelled()));
    }

    // The bell and the cards

    /// What waits for the person at the features, if the bell doesn't show that yet.
    pub fn take_waits(&mut self) -> Option<Vec<WaitsKey>> {
        if !std::mem::take(&mut self.waits_may_differ) {
            return None;
        }
        let mut all: Vec<WaitsKey> = Vec::new();
        for at in 0..self.all.len() {
            let name = self.all[at].its.name;
            for its in self.all[at].waits.clone().iter() {
                let key = key_of(name, its);
                // The rows of a list are told apart by their keys.
                if all.contains(&key) {
                    self.is_wrong(at, "it lets the same thing wait twice");
                } else {
                    all.push(key);
                }
            }
        }
        if self.in_the_bell.as_ref() == Some(&all) {
            return None;
        }
        self.in_the_bell = Some(all.clone());
        Some(all)
    }

    /// With what the page of this feature is opened for a row of the bell, or `None` when nothing waits there any more.
    pub fn of_a_row(&self, row: &WaitsKey) -> Option<(&'static str, Parcel)> {
        let one = &self.all[self.at(&row.feature)?];
        let its = one
            .waits
            .iter()
            .find(|its| key_of(one.its.name, its) == *row)?;
        Some((one.its.name, its.opens.clone()))
    }

    /// The feature that has the page for this card, and with what that page is opened.
    pub fn of_a_card(&self, kind: &str, card: &ApprovalKey) -> Option<(&'static str, Parcel)> {
        let all = self.all.iter();
        let mut its = all.filter_map(|one| {
            let what = one.its.of_a_card(kind, &card.computer, card.id.as_str())?;
            Some((one.its.name, what))
        });
        its.next()
    }

    /// The names of the features whose page has something new for the screens.
    pub fn with_news(&self) -> Vec<&'static str> {
        let news = |one: &&One| one.page.as_ref().is_some_and(|page| page.is_news);
        self.all
            .iter()
            .filter(news)
            .map(|one| one.its.name)
            .collect()
    }

    /// The newest page of this feature, with a revision, its number and whether it's over.
    pub fn take_page(&mut self, name: &str) -> Option<(u64, PageNumber, Option<Parcel>, bool)> {
        let at = self.at(name)?;
        let page = self.all[at].page.as_mut().filter(|page| page.is_news)?;
        page.is_news = false;
        self.revision += 1;
        let newest = page.newest.clone();
        Some((self.revision, page.number, newest, page.is_over))
    }

    /// The screens have lost this page. It's whole, so the same one comes once more.
    pub fn starts_over(&mut self, name: &str) {
        if let Some(at) = self.at(name)
            && let Some(page) = &mut self.all[at].page
        {
            page.is_news = page.newest.is_some() || page.is_over;
        }
    }

    // What the others say

    pub fn hears(&mut self, report: ChatReport, now: Millis) {
        self.events.extend(self.places.hears(report, now));
    }

    pub fn has_fetched(&mut self, number: WebNumber, end: Result<Fetched, Failure>) {
        self.events.extend(self.web.hears(number, end));
    }

    pub fn begin_dispatch(&mut self, number: u64, now: Now) -> phone_feature::Dispatch {
        self.taps
            .get(&number)
            .map_or(phone_feature::Dispatch::Refuse, |&(at, its)| {
                self.all[at].its.begin_dispatch(its, now)
            })
    }

    pub fn tapped(&mut self, number: u64, end: TapEnd) {
        self.withdraw_presence(number);
        self.one_attempt_taps.remove(&number);
        if let Some((at, its)) = self.taps.remove(&number) {
            self.events.push_back((at, Event::Tapped(its, end)));
        }
    }

    pub fn take_one_attempt_taps(&mut self) -> BTreeSet<u64> {
        std::mem::take(&mut self.one_attempt_taps)
    }

    pub fn signed(&mut self, number: u64, end: SignEnd) {
        if let Some(its) = self.prompts.remove(&number) {
            self.events
                .push_back((its.feature, Event::Signed(its.number, end)));
        }
    }

    pub fn checked(&mut self, number: u64, end: Checked) {
        if let Some(its) = self.prompts.remove(&number) {
            self.events
                .push_back((its.feature, Event::Checked(its.number, end)));
        }
    }

    /// One of Android's own pages has ended.
    pub fn has_ended(&mut self, number: u64, end: AndroidEnd) {
        if let Some(its) = self.prompts.remove(&number)
            && let PromptKind::Android(kind) = its.what
        {
            let end = Event::Android(its.number, kind.checked(end));
            self.events.push_back((its.feature, end));
        }
    }

    /// The vault of this computer knows the phone's keys now, or doesn't take them.
    pub fn registered(&mut self, computer: u32, end: &Result<(), Option<String>>) {
        (self.events).extend(self.seals.registered(ComputerId(computer), end));
    }

    /// The key for a seal was read. The page can have gone behind another one meanwhile.
    pub fn has_the_deposit_key(&mut self, number: u64, key: Option<DepositSecret>) {
        let Some((at, its)) = self.seals.takes_a_key(number) else {
            return;
        };
        let key = key.filter(|_| self.lies_on_top(at) && !self.is_held);
        self.events.push_back((at, Event::DepositKey(its, key)));
    }

    fn lies_on_top(&self, at: usize) -> bool {
        let page = self.all[at].page.as_ref().filter(|page| !page.is_over);
        page.is_some_and(|page| self.on_top == Some(page.number))
    }

    /// The phone was locked. Whoever unlocks it may be somebody else, so nobody signs any more what was asked for before.
    pub fn were_locked(&mut self) {
        if self.need_nothing() {
            return;
        }
        let all = 0..self.all.len();
        self.events.extend(all.map(|at| (at, Event::Locked)));
        self.ends_prompts(|_| true);
        self.events.extend(self.seals.gives_no_key(None));
    }

    pub fn was_found(&mut self, feature: &str, key: Key, value: Option<Vec<u8>>) {
        if let Some(at) = self.at(feature) {
            self.events.push_back((at, Event::Found(key, value.into())));
        }
    }

    fn finds_sealed(&mut self, at: usize, key: Key) {
        let found = match self.all[at].sealed.get(&key.name) {
            None => Found::Nothing,
            Some((_, Some(value))) => Found::Value(value.to_vec()),
            Some((_, None)) => Found::Unreadable,
        };
        self.events.push_back((at, Event::Found(key, found)));
    }

    // The time

    pub fn wake_at(&self) -> Option<Millis> {
        if self.need_nothing() {
            return None;
        }
        let all = self.all.iter().filter_map(One::wake_at);
        all.chain(self.places.wake_at()).min()
    }

    pub fn tick(&mut self, now: Millis) {
        if self.need_nothing() {
            return;
        }
        if self.places.wake_at().is_some_and(|at| at <= now) {
            self.places.tick(now);
        }
        for (at, one) in self.all.iter_mut().enumerate() {
            if one.wake_at().is_some_and(|at| at <= now) {
                one.woken = Some(now);
                self.events.push_back((at, Event::Wakes));
            }
        }
    }

    // The work

    /// Gives everybody what waits for them, and says what follows from it. Nothing at all means that nothing waits any more.
    ///
    /// Nothing of the web goes before `has_driver`: a question to a computer has a session, and with that a driver, but the catalog can be
    /// asked while the keys of the phone aren't open yet.
    pub fn go_on(&mut self, has_driver: bool, now: Now) -> Vec<Does> {
        if self.need_nothing() {
            return std::mem::take(&mut self.does);
        }
        loop {
            while let Some((at, event)) = self.events.pop_front() {
                self.heard += 1;
                assert!(
                    self.heard < AT_ONCE,
                    "the feature {} never comes to rest",
                    self.all[at].its.name
                );
                let one = &mut self.all[at];
                let orders = one.its.hears(event, &self.facts, now);
                let waits = one.its.waits();
                if !Arc::ptr_eq(waits, &one.waits) {
                    one.waits = waits.clone();
                    self.waits_may_differ = true;
                }
                let mut is_unwritten = false;
                for order in orders {
                    self.does(at, order, &mut is_unwritten);
                }
            }
            if self.is_held {
                break;
            }
            let ranks: Vec<Rank> = self.all.iter().map(|one| self.rank(one)).collect();
            if has_driver {
                let web = self.web.go_on(|at| ranks[at]);
                self.does.extend(web.into_iter().map(Does::Order));
            }
            let is_decided = |its: &Wanted| {
                let (service, operation) = (its.call.service, its.call.operation);
                let said = self.offers.get(&its.session);
                said.is_some_and(|its| its.offers.of(service, operation) != Offer::NotKnownYet)
            };
            let (orders, lost) = (self.places).go_on(|at| ranks[at], is_decided, now.steady);
            self.does.extend(orders.into_iter().map(ordered));
            if lost.is_empty() {
                break;
            }
            self.events.extend(lost);
        }
        let signs = self.places.take_signs().into_iter();
        self.does.extend(signs.map(Does::Life));
        std::mem::take(&mut self.does)
    }

    fn rank(&self, one: &One) -> Rank {
        match &one.page {
            Some(page) if self.on_top == Some(page.number) => Rank::OnTop,
            Some(page) if !page.is_over => Rank::Open,
            _ => Rank::Unseen,
        }
    }

    fn next(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    /// For the record, and in a test the end: the feature does something that it mustn't.
    fn is_wrong(&mut self, at: usize, what: &str) {
        let name = self.all[at].its.name;
        debug_assert!(false, "the feature {name}: {what}");
        self.does.push(Does::Note(name, what.to_owned()));
    }

    fn does(&mut self, at: usize, order: Order<Parcel, Parcel>, is_unwritten: &mut bool) {
        match order {
            Order::Ask {
                number,
                session,
                call,
                patience,
            } => self.wants(at, number, (session, call), Some(patience)),
            Order::Watch {
                number,
                session,
                call,
            } => self.wants(at, number, (session, call), None),
            Order::Fetch {
                number,
                path,
                patience,
            } => {
                if self.web.has(at, number) {
                    return self.is_wrong(at, "a number is used twice");
                }
                if !self.all[at].its.fetches || !web::is_a_path(&path) {
                    self.is_wrong(at, "it mustn't fetch that");
                    let lost = Event::Fetched(number, Err(Failure::Lost));
                    return self.events.push_back((at, lost));
                }
                self.web.wants(at, number, path, patience);
            }
            Order::Forget(number) => self.forgets(at, number),
            Order::TakeBack(number) => {
                if let Some((&global, _)) = self.taps.iter().find(|(global, its)| {
                    **its == (at, number) && self.one_attempt_taps.contains(global)
                }) {
                    self.does.push(Does::WithdrawTap(global));
                    return;
                }
                let (order, end) = self.places.takes_back(at, number);
                self.does.extend(order.map(ordered));
                self.events.extend(end);
            }
            Order::Tap(tap) => self.taps(at, tap, *is_unwritten, false),
            Order::TapOnce(tap) => self.taps(at, tap, *is_unwritten, true),
            Order::Sign {
                number,
                bytes,
                sentence,
            } => {
                if let Some(prompt) = self.prompts_for(at, number, PromptKind::Sign) {
                    self.does.push(Does::Sign(prompt, bytes, sentence));
                }
            }
            Order::SignByTap {
                number,
                computer,
                session,
                grant,
            } => {
                if let Some(prompt) = self.prompts_for(at, number, PromptKind::Sign) {
                    self.does
                        .push(Does::SignByTap(prompt, computer, session, grant));
                }
            }
            Order::Check { number, what } => {
                if let Some(prompt) = self.prompts_for(at, number, PromptKind::Check) {
                    self.does.push(Does::Check(prompt, what));
                }
            }
            Order::Android { number, what } => {
                let kind = PromptKind::Android(what.kind());
                if let Some(prompt) = self.prompts_for(at, number, kind) {
                    self.does.push(Does::Android(prompt, what));
                }
            }
            Order::Register { number, computer } => self.wants_a_registration(at, number, computer),
            Order::DepositKey(number) => self.wants_the_deposit_key(at, number),
            Order::Keep { key, about, value } => {
                *is_unwritten |= !self.keeps(at, key, about, value);
            }
            Order::Find(key) => match key.place {
                Place::Lasting => {
                    let its = self.all[at].lasting.get(&key.name);
                    let value = its.map(|(_, value)| value.clone());
                    self.events.push_back((at, Event::Found(key, value.into())));
                }
                Place::Sealed if self.is_unsealed => self.finds_sealed(at, key),
                Place::Sealed => self.all[at].finds.push(key),
                Place::Passing => {
                    let job = FeatureJob::FindPassing(self.all[at].its.name, key.name);
                    self.does.push(Does::Job(job));
                }
            },
            Order::Shows(number, shown) => match &mut self.all[at].page {
                Some(page) if page.number == number && !page.is_over => {
                    page.newest = Some(shown);
                    page.is_news = true;
                }
                _ => {}
            },
            Order::Portraits(number, portraits) => {
                if let Some(page) = &mut self.all[at].page
                    && page.number == number
                    && !page.is_over
                    && page.portraits != portraits
                {
                    page.portraits = portraits;
                    self.shows_other_portraits();
                }
            }
            Order::Dictates(number, fields) => self.dictates(at, number, fields),
            Order::Ends(number, last) => {
                let page = self.all[at].page.as_mut();
                let page = page.filter(|page| page.number == number && !page.is_over);
                if let Some(page) = page {
                    page.newest = last;
                    // The last word can still show them, and what is drawn already stays in its file.
                    page.portraits.clear();
                    (page.is_over, page.is_news) = (true, true);
                    let speech = std::mem::take(&mut page.speech);
                    self.drops_speech(at, speech);
                    self.shows_other_portraits();
                    self.has_left(at, number);
                }
            }
            Order::Calls(what) => {
                // While the person signs out, they read what they lose, and nothing comes between.
                if self.facts.in_front && !self.is_held {
                    let name = self.all[at].its.name;
                    self.does.push(Does::Calls(name, what));
                }
            }
            Order::GoTo(place) => self.does.push(Does::GoTo(place)),
            Order::ResetIsRead(reset) => self.does.push(Does::ResetIsRead(reset)),
            Order::Hire(hire) => self.does.push(Does::Hire(hire, !self.is_held)),
            Order::HireAgain(key) if !self.is_held => self.does.push(Does::HireAgain(key)),
            // The person signs out. It stands as it did.
            Order::HireAgain(_) => {}
            Order::HireSeen(key) => self.does.push(Does::HireSeen(key)),
            Order::Owes(computer, what) => {
                if !may_be_ordered(&what) {
                    return self.is_wrong(at, "it owes something that isn't a feature's");
                }
                // The person signs out and has read what they lose. If they stay after all, the page shows that this wasn't done.
                if !self.is_held {
                    self.does.push(Does::Owes(computer, what));
                }
            }
            Order::SawNotices(saw) => {
                let page = self.all[at].page.as_ref();
                if page.is_some_and(|page| !page.is_over) && self.facts.in_front {
                    self.does.push(Does::SawNotices(saw));
                }
            }
            Order::ReadsRoom(room, mark) => self.does.push(Does::ReadsRoom(room, mark)),
            Order::ReadsWork(fonso, work) => self.does.push(Does::ReadsWork(fonso, work)),
            Order::ReviewSeen(seen) => self.does.push(Does::ReviewSeen(seen)),
            Order::Tells(told) => {
                if !self.all[at].its.tells.contains(&told.kind()) {
                    return self.is_wrong(at, "it tells something that isn't its own");
                }
                let mut facts = Facts::clone(&self.facts);
                facts.told.hears(told);
                self.knows(facts);
            }
            Order::ApprovalKeyFront(number, front) => {
                if let Some(page) = self.all[at]
                    .page
                    .as_mut()
                    .filter(|page| page.number == number && !page.is_over)
                {
                    page.approval_key_front = front;
                }
            }
            Order::AskApprovalKeyAgain(number, computer) => {
                let page = self.all[at].page.as_ref();
                if !self.is_held && page.is_some_and(|page| page.number == number && !page.is_over)
                {
                    self.does.push(Does::AskApprovalKeyAgain(computer));
                }
            }
            Order::ReadVaultHold(number, computer) => {
                let page = self.all[at].page.as_ref();
                if !self.is_held && page.is_some_and(|page| page.number == number && !page.is_over)
                {
                    self.does.push(Does::ReadVaultHold(computer));
                }
            }
            Order::ServiceRules(number, computer) => {
                let page = self.all[at].page.as_mut();
                if let Some(page) = page.filter(|page| page.number == number) {
                    page.rules_of = computer;
                }
            }
            Order::PermissionsMayDiffer(computer) => {
                self.does.push(Does::PermissionsMayDiffer(computer));
            }
            Order::Note(line) => {
                let name = self.all[at].its.name;
                self.does.push(Does::Note(name, line));
            }
        }
    }

    /// The number of a new prompt of Android's. Only a page that the person sees gets one, and none while they sign out. For any other the
    /// prompt has ended with this.
    fn prompts_for(&mut self, feature: usize, number: Number, what: PromptKind) -> Option<u64> {
        let its = Prompted {
            feature,
            number,
            what,
        };
        let page = self.all[feature].page.as_ref();
        let is_seen = page.is_some_and(|page| self.facts.is_seen(page.number));
        if !is_seen || self.is_held {
            self.events.push_back(its.cancelled());
            return None;
        }
        let prompt = self.next();
        self.prompts.insert(prompt, its);
        Some(prompt)
    }

    fn wants(
        &mut self,
        at: usize,
        number: Number,
        (session, call): (Session, Its),
        patience: Option<Millis>,
    ) {
        let computer = self.facts.computer_in(session);
        let computer = computer.map(|its| (its.id, its.key.clone()));
        let is_over = computer.is_none();
        let (id, computer) = computer.unwrap_or_else(|| (ComputerId(0), "".into()));
        let always = self.all[at].its.always;
        let wanted = Wanted {
            feature: at,
            number,
            session,
            id,
            computer,
            always: patience.is_none() && always == Some((call.service, call.operation)),
            call: call_of(&call),
            patience,
        };
        let kind = if patience.is_some() {
            Kind::Question
        } else {
            Kind::Watch
        };
        if self.places.has(at, number) {
            return self.is_wrong(at, "a number is used twice");
        }
        if kind_of(call.service, call.operation) != Some(kind) {
            self.is_wrong(
                at,
                &format!("{} isn't listed as a {kind:?}", call.operation),
            );
            return self.events.push_back(wanted.lost());
        }
        if is_over {
            return self.events.push_back(wanted.lost());
        }
        self.places.wants(wanted);
    }

    fn forgets(&mut self, at: usize, number: Number) {
        if let Some(order) = self.places.forgets(at, number) {
            self.does.push(ordered(order));
        }
        let web = self.web.forgets(at, number);
        self.does.extend(web.map(Does::Order));
        let is_it = |its: &Prompted| (its.feature, its.number) == (at, number);
        let its = self.prompts.iter().find(|(_, its)| is_it(its));
        if let Some((prompt, its)) = its.map(|(prompt, its)| (*prompt, *its)) {
            if !its.has_its_own_end() {
                self.prompts.remove(&prompt);
            }
            self.does.push(Does::EndPrompt(prompt));
        }
        self.seals.forgets(at, number);
        // Its end can wait here already, behind the event that has made the feature forget it.
        self.events
            .retain(|(whose, event)| *whose != at || about(event) != Some(number));
    }

    fn taps(&mut self, at: usize, tap: Tap, is_unwritten: bool, once: bool) {
        let is_listed = match &tap.change {
            Change::Known(_) => !once,
            Change::Call { call, .. } => {
                let is_change = kind_of(call.service, call.operation) == Some(Kind::Change);
                let its = &self.all[at].its;
                is_change && its.changes.contains(&(call.service, call.operation))
            }
        };
        if !is_listed {
            self.is_wrong(at, "a tap is no change that it has named");
        }
        // It mustn't leave when what the feature keeps for it was refused. While the person signs out nothing leaves either: they have
        // agreed to a list of what will be lost, and a new tap isn't on it.
        if !is_listed || is_unwritten || self.is_held {
            let end = Event::Tapped(tap.number, TapEnd::NotSent);
            return self.events.push_back((at, end));
        }
        let number = self.next();
        self.taps.insert(number, (at, tap.number));
        if let Change::Call { expects, .. } = &tap.change
            && !expects.is_empty()
        {
            self.presence.waiting.insert(number, (expects, false));
        }
        if once {
            self.one_attempt_taps.insert(number);
        }
        self.does
            .push(Does::Tap(number, self.all[at].its.name, tap, once));
    }

    /// `false` when it was refused.
    fn keeps(
        &mut self,
        at: usize,
        key: Key,
        about: Option<ComputerId>,
        value: Option<Vec<u8>>,
    ) -> bool {
        let one = &mut self.all[at];
        let (name, most) = (one.its.name, one.its.keeps);
        if key.place == Place::Sealed && !self.is_unsealed {
            let line = "the store's key isn't open, so nothing was sealed";
            self.does.push(Does::Note(name, line.to_owned()));
            return false;
        }
        let about = about.map(|id| self.facts.computer(id).map(|its| its.key.clone()));
        let job = match (key.place, value, about) {
            // Its computer is unpaired, and what is about it goes with it.
            (_, Some(_), Some(None)) => return true,
            (Place::Passing, None, _) => FeatureJob::DropPassing(name, key.name),
            (Place::Lasting, None, _) => {
                one.lasting.remove(&key.name);
                FeatureJob::DropLasting(name, key.name)
            }
            (Place::Sealed, None, _) => {
                one.sealed.remove(&key.name);
                FeatureJob::DropSealed(name, key.name)
            }
            (place, Some(value), about) => {
                let kept = KeptOfFeature {
                    feature: name.to_owned(),
                    key: key.name,
                    computer: about.flatten(),
                    value,
                };
                let size = kept.key.len() + kept.value.len();
                match place {
                    Place::Passing if size > most => {
                        self.does.push(Does::Note(name, too_large(&kept.key, size)));
                        return false;
                    }
                    Place::Lasting | Place::Sealed
                        if one.lasts_beside(place, &kept.key) + size > one.its.lasts =>
                    {
                        self.does.push(Does::Note(name, too_large(&kept.key, size)));
                        return false;
                    }
                    Place::Passing => FeatureJob::KeepPassing(kept, most),
                    Place::Lasting => {
                        let its = (kept.computer.clone(), kept.value.clone());
                        one.lasting.insert(kept.key.clone(), its);
                        FeatureJob::KeepLasting(kept)
                    }
                    Place::Sealed => {
                        let value = Some(Zeroizing::new(kept.value.clone()));
                        let its = (kept.computer.clone(), value);
                        one.sealed.insert(kept.key.clone(), its);
                        FeatureJob::KeepSealed(kept)
                    }
                }
            }
        };
        self.does.push(Does::Job(job));
        true
    }
}

/// Only how much it is. A key can name something private.
fn too_large(key: &str, size: usize) -> String {
    let beginning: String = key.chars().take_while(char::is_ascii_lowercase).collect();
    format!("{size} bytes are too much to keep under {beginning}")
}

/// What was ordered and can be forgotten, if the event is about such a thing. A tap can't be, and a page of Android's own has its end
/// all the same.
fn about(event: &Event<Parcel, Parcel>) -> Option<Number> {
    match event {
        Event::Answered(number, _)
        | Event::WatchStands(number)
        | Event::Frame(number, _)
        | Event::WatchEnded(number, _)
        | Event::Fetched(number, _)
        | Event::Registered(number, _)
        | Event::DepositKey(number, _)
        | Event::Signed(number, _)
        | Event::Checked(number, _) => Some(*number),
        _ => None,
    }
}

fn key_of(feature: &str, its: &Waits<Parcel>) -> WaitsKey {
    WaitsKey {
        feature: feature.into(),
        code: its.code.into(),
        computer: its.computer.clone(),
        since: its.since,
    }
}

fn call_of(its: &Its) -> Call {
    Call {
        service: its.service,
        operation: its.operation,
        params: its.params.clone(),
    }
}

impl One {
    /// How many bytes everything takes that lasts, sealed or not, without what is kept under this key.
    fn lasts_beside(&self, place: Place, key: &str) -> usize {
        let isnt_it = |its: Place, name: &str| (its, name) != (place, key);
        let open = (self.lasting.iter())
            .filter(|(name, _)| isnt_it(Place::Lasting, name))
            .map(|(name, (_, value))| name.len() + value.len());
        let sealed = (self.sealed.iter())
            .filter(|(name, _)| isnt_it(Place::Sealed, name))
            .map(|(name, (_, value))| name.len() + value.as_ref().map_or(0, |value| value.len()));
        open.chain(sealed).sum()
    }

    fn has_open(&self, number: PageNumber) -> bool {
        let page = self.page.as_ref().filter(|page| !page.is_over);
        page.is_some_and(|page| page.number == number)
    }

    /// When it wants to be woken. One that names a moment that has passed when it was woken last mustn't keep the loop busy.
    fn wake_at(&self) -> Option<Millis> {
        let at = self.its.wake_at()?;
        match self.woken {
            Some(woken) if at <= woken => Some(woken.saturating_add(AGAIN)),
            _ => Some(at),
        }
    }
}
