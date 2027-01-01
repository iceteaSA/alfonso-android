//! The object that joins the three parts. Reading says what the computer has, the draft what the person wants, and the save what
//! goes out. Here stands what one of them means for the others.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use phone_permissions::{CannotRevokeAll, revoke_all_params};
use phone_wire::services::{CINGULATE, PLEXUS};

use crate::{
    draft::{AbilityWish, Change, Choosing, Draft, Fallen, Grant, Item, PluginWish, unticked_of},
    events::{Came, Chat, Event, Fonso, InProject, Millis, Order, Place, Read, Signs, Tab, Tap},
    facts::*,
    page::{AbilityNote, NotSaved, PluginNote, Said, Shown, Update},
    reading::{A_LIST, AskId, News, Reading, What},
    save::{Became, Detail, End, OffScope, Request, Save, Step, StepId, Went},
    sharing::{Sharing, SheetNames, SignSheet, Turned},
};

/// A change that was sent and whose end nobody knows.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Doubt {
    Item(Item),
    Plugin(Arc<str>),
    Ability(Arc<str>),
}

/// A plugin that is being turned off. Its change has left the draft, so that no later save sends it a second time.
#[derive(Clone, Debug)]
pub(crate) struct Leaving {
    /// The row that the person has seen.
    row: Plugin,
    pub phase: LeavingPhase,
    /// The person has thrown their changes away since. Then it isn't marked again, whatever becomes of it.
    is_discarded: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LeavingPhase {
    Out,
    /// The computer has done it. A list has to show that it's off.
    Taken,
    /// The computer has saved it and not done it yet.
    Pending(Option<Arc<str>>),
    NotKnown,
}

/// The service hasn't heard of the key that has signed. The computer has it, so it's a matter of moments.
const SIGNER_UNKNOWN: &str = "signer_unknown";
/// The plugin was updated after the person has read what they signed.
const GRANT_CHANGED: &str = "grant_changed";
/// The pauses before the same signed permission goes again to a service that didn't know the key.
const PAUSES: [Millis; 3] = [1_000, 3_000, 5_000];

/// What the page had to say when "Save" was tapped. It says so again when nothing has gone out.
#[derive(Debug)]
struct Before {
    said: Vec<Said>,
    flow_notes: BTreeMap<Arc<str>, NotSaved>,
    plugin_notes: BTreeMap<Arc<str>, PluginNote>,
    ability_notes: BTreeMap<Arc<str>, AbilityNote>,
    doubts: BTreeSet<Doubt>,
}

/// The save, from the tap to "Saved".
#[derive(Debug)]
pub(crate) struct Saving {
    save: Save,
    /// Not everything is surely saved: the computer has said "no" to a part, a part was never sent, or it's gone for another reason.
    has_failed: bool,
    /// What has to be read before the page can be changed again. Empty while a step is out.
    reads_back: BTreeSet<What>,
    /// What the steps were about.
    touched: BTreeSet<What>,
    is_reading_back: bool,
    /// The plugins that are to be turned on, until the person has answered the sheet for them. No step goes before that.
    sharing: Option<Sharing>,
    /// The permissions list needed by the next step before revoking a shared permission.
    revoke_read: Option<AskId>,
    /// `None` as soon as a step has gone.
    before: Option<Before>,
    /// Plugins that were updated after they were signed for. They are prepared anew when all other steps have ended.
    changed: Vec<Arc<str>>,
    /// How often a signed permission went again because the service didn't know the key.
    tries: usize,
    /// It goes again after a pause.
    is_waiting: bool,
    /// Nobody looks at it any more, so nothing begins by itself.
    is_stopped: bool,
}

/// What one Fonso is made of: the page, what the person changes on it, and saving that. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Makeup {
    pub(crate) fonso: Fonso,
    pub(crate) reading: Reading,
    pub(crate) draft: Draft,
    /// These parts of a draft from before the end of the app weren't compared with the computer yet.
    pub(crate) uncompared: BTreeSet<What>,
    pub(crate) running: RunningFlows,
    pub(crate) place: Place,
    /// The app's own list says that it moves, and not only a refusal.
    the_list_says_moving: bool,

    pub(crate) choosing: BTreeMap<Arc<str>, Choosing>,
    /// Abilities that the person has turned on, and whose choices are still being read.
    pub(crate) starting: BTreeSet<Arc<str>>,
    /// Abilities whose choice has to be made anew when the choices are there.
    pub(crate) choose_anew: BTreeSet<Arc<str>>,
    /// Abilities whose choice is open.
    pub(crate) open: BTreeSet<Arc<str>>,
    pub(crate) searches: BTreeMap<(Arc<str>, Arc<str>), Arc<str>>,

    pub(crate) saving: Option<Saving>,
    /// Requests for flows that the computer is still setting up.
    pub(crate) being_set_up: Vec<Request>,
    /// Requests that the computer may have taken, and whose end nobody knows. The same changes go under the same key again. One leaves
    /// this list only with an answer that settles it, or when the computer has moved on without it.
    unfinished: Vec<Request>,
    pub(crate) doubts: BTreeSet<Doubt>,
    pub(crate) leaving: BTreeMap<Arc<str>, Leaving>,

    pub(crate) said: Vec<Said>,
    pub(crate) flow_notes: BTreeMap<Arc<str>, NotSaved>,
    pub(crate) plugin_notes: BTreeMap<Arc<str>, PluginNote>,
    pub(crate) ability_notes: BTreeMap<Arc<str>, AbilityNote>,
    /// Plugins of the save under way that only count on this computer, while others count on all.
    pub(crate) only_here: BTreeSet<Arc<str>>,
    names: Option<SheetNames>,
    /// The number of the last sheet and the last signature.
    last_sheet: u64,

    pub(crate) is_open: bool,
    is_in_front: bool,
    pub(crate) tab: Tab,
    pub(crate) tool: Option<Arc<str>>,
    is_watched: bool,
    /// The revision that the first notice of a watch has named while a reading was out.
    first_notice: Option<i64>,
    last_step: u64,
    orders: Vec<Order>,
    shown: Shown,
}

impl Makeup {
    /// `kept` is what [`to_keep`](Self::to_keep) has given before the app ended. What can't be read is no draft.
    pub fn new(fonso: Fonso, kept: Option<&[u8]>) -> Self {
        let draft = kept.and_then(|kept| Draft::read(kept, &fonso.id, &fonso.computer));
        let draft = draft.unwrap_or_default();
        let mut uncompared = BTreeSet::new();
        if !draft.items.is_empty() {
            uncompared.insert(What::Configuration);
        }
        if !draft.plugins.is_empty() {
            uncompared.insert(What::Plugins);
        }
        if !draft.abilities.is_empty() {
            uncompared.insert(What::Abilities);
        }
        Self {
            reading: Reading::new(fonso.clone()),
            fonso,
            draft,
            uncompared,
            running: RunningFlows::NotRead,
            place: Place::Here,
            the_list_says_moving: false,
            choosing: BTreeMap::new(),
            starting: BTreeSet::new(),
            choose_anew: BTreeSet::new(),
            open: BTreeSet::new(),
            searches: BTreeMap::new(),
            saving: None,
            being_set_up: Vec::new(),
            unfinished: Vec::new(),
            doubts: BTreeSet::new(),
            leaving: BTreeMap::new(),
            said: Vec::new(),
            flow_notes: BTreeMap::new(),
            plugin_notes: BTreeMap::new(),
            ability_notes: BTreeMap::new(),
            only_here: BTreeSet::new(),
            names: None,
            last_sheet: 0,
            is_open: false,
            is_in_front: true,
            tab: Tab::Tools,
            tool: None,
            is_watched: false,
            first_notice: None,
            last_step: 0,
            orders: Vec::new(),
            shown: Shown::default(),
        }
    }

    /// Takes one event and says what to do. `now` is the time of day in Unix milliseconds. After it, [`updates`](Self::updates)
    /// has what is another one on the screen.
    #[must_use = "what isn't done never ends"]
    pub fn handle(&mut self, event: Event<'_>, now: Millis) -> Vec<Order> {
        match event {
            Event::SetupRests => match self.reading.trouble(&What::Configuration) {
                Some(_) => self.reading.lanes().refresh(What::Configuration),
                None => self.reading.lanes().want(What::Configuration),
            },
            Event::Opens(tab) => {
                self.is_open = true;
                self.tab = tab;
                self.shown.forget();
                self.reading.lanes().refresh(What::Configuration);
                self.shows_tab();
                self.reads_for_the_draft();
            }
            Event::Shows(tab) => {
                self.tab = tab;
                self.shows_tab();
            }
            Event::Closes => {
                self.is_open = false;
                self.tool = None;
                self.stop_saving();
            }
            Event::OpensTool(tag) => self.tool = tag,
            Event::InFront(is_in_front) => {
                let comes = is_in_front && !self.is_in_front;
                self.is_in_front = is_in_front;
                if comes && self.is_open {
                    self.renew_what_is_shown();
                }
                if !is_in_front {
                    self.nobody_looks();
                }
            }
            Event::SessionUp => {
                if self.is_open && self.is_in_front {
                    self.renew_what_is_shown();
                }
            }
            Event::Notice(body) => self.notice(body),
            Event::Again => self.again(),
            Event::Runs(place) => {
                self.the_list_says_moving = place == Place::Moving;
                self.runs(place);
            }
            Event::Belongs { project, chat } => self.belongs(project, chat),
            Event::Running(flows) => self.running = flows,
            Event::Heard(id, came) => self.heard(id, &came, now),
            Event::Tap(tap) => {
                if self.can_be_changed() {
                    self.tap(tap);
                }
            }
            Event::OpensAbility { id, is_open } => self.opens_ability(id, is_open),
            Event::Searches {
                ability,
                section,
                text,
            } => {
                match text.trim().is_empty() {
                    true => self.searches.remove(&(ability, section)),
                    false => self.searches.insert((ability, section), text),
                };
            }
            Event::Save { key } => self.save(key),
            Event::Discard => self.discard(),
            Event::Ended(id, end) => self.ended(id, &end),
            Event::Names(names) => self.names = Some(names),
            Event::Signs { sheet, key, now } => {
                let id = self.last_sheet + 1;
                if let Some((sign, bytes)) = self
                    .sharing()
                    .and_then(|its| its.sign(sheet, id, &key, now))
                {
                    self.last_sheet = id;
                    self.orders.push(Order::Sign(sign, Signs(bytes)));
                }
            }
            Event::Signed(id, end) => {
                if let Some(signed) = self.sharing().and_then(|its| its.signed(id, end))
                    && let Some(saving) = &mut self.saving
                {
                    saving.sharing = None;
                    saving.tries = 0;
                    saving.save.has_signed(signed);
                    self.goes_on();
                }
            }
            Event::ClosesSheet(sheet) => {
                if self.sharing().is_some_and(|its| its.is_asked(sheet)) {
                    self.drops_the_sheet();
                }
            }
            Event::Waited => {
                if let Some(saving) = self.saving.as_mut().filter(|saving| saving.is_waiting) {
                    saving.is_waiting = false;
                    self.goes_on();
                }
            }
        }
        self.doubts.retain(|doubt| match doubt {
            Doubt::Item(item) => self.draft.items.contains_key(item),
            Doubt::Plugin(package) => self.draft.plugins.contains_key(package),
            Doubt::Ability(id) => self.draft.abilities.contains_key(id),
        });
        self.ability_notes.retain(|id, note| {
            *note != AbilityNote::NotKnown || self.doubts.contains(&Doubt::Ability(id.clone()))
        });
        let mut leaving = self.leaving.values();
        if self.doubts.is_empty() && !leaving.any(|it| it.phase == LeavingPhase::NotKnown) {
            self.said.retain(|said| *said != Said::NotKnown);
        }
        let watches = self.is_open && self.is_in_front && self.place != Place::Elsewhere;
        if watches != self.is_watched {
            self.is_watched = watches;
            self.orders.push(Order::Watch(watches));
        }
        let mut orders = std::mem::take(&mut self.orders);
        orders.extend(self.reading.take_reads().into_iter().map(Order::Read));
        orders
    }

    /// What has changed on the screen since the last call.
    #[must_use = "the screen shows something old otherwise"]
    pub fn updates(&mut self) -> Vec<Update> {
        let mut shown = std::mem::take(&mut self.shown);
        let updates = shown.follow(self);
        self.shown = shown;
        updates
    }

    /// The rows of any tab as they are now, for tests that look at all of them after each event.
    #[doc(hidden)]
    pub fn peek(&self, tab: Tab) -> crate::page::Page {
        self.page_of(tab)
    }

    /// The page of any tool, for the same tests.
    #[doc(hidden)]
    pub fn peek_tool(&self, tag: &str) -> Option<crate::page::ToolPage> {
        self.tool_page(tag)
    }

    /// What the current configuration explicitly says about the persona.
    pub fn persona_info(&self) -> Option<&phone_wire::PersonaInfo> {
        self.reading.configuration.as_ref()?.persona_info.as_ref()
    }

    /// What will change at the next refresh. An existing details reply can supply titles but not decide whether a change is pending.
    pub fn persona_change(
        &self,
        active: Option<&phone_wire::PersonaIdentity>,
        pending: Option<&phone_wire::PersonaIdentity>,
    ) -> Option<crate::PersonaChange> {
        let (now, next) = self.reading.configuration.as_ref()?.persona_pair.as_ref()?;
        let title = |from: &phone_wire::PersonaIdentity,
                     other: Option<&phone_wire::PersonaIdentity>| {
            from.title.clone().or_else(|| {
                let other =
                    other.filter(|other| other.id == from.id && other.version == from.version)?;
                other.title.clone()
            })
        };
        let current = title(now, active)?;
        if now.id == next.id {
            return (now.version.is_some()
                && next.version.is_some()
                && now.version != next.version)
                .then_some(crate::PersonaChange::Version { current });
        }
        Some(match title(next, pending) {
            Some(next) => crate::PersonaChange::Named { current, next },
            None => crate::PersonaChange::Unnamed { current },
        })
    }

    /// The draft for Android's saved state, bounded in its length. `None` if there's nothing to keep.
    ///
    /// What is out isn't in it: when the app ends, that is settled without the page, and a second time would be one too many. What
    /// hasn't left yet is in it.
    pub fn to_keep(&self) -> Option<Vec<u8>> {
        let mut draft = self.draft.clone();
        let out = self.saving.as_ref().and_then(|saving| saving.save.is_out());
        let requests = match out {
            Some(Went::Configure(request)) => Some(request),
            _ => None,
        };
        for item in requests
            .into_iter()
            .chain(&self.being_set_up)
            .flat_map(|it| it.items.keys())
        {
            draft.items.remove(item);
        }
        match out {
            Some(Went::Other(Step::PluginOn { package, .. })) => {
                draft.plugins.remove(package);
            }
            Some(Went::Other(Step::Abilities(grants))) => {
                draft
                    .abilities
                    .retain(|id, _| grants.iter().all(|(out, _)| out != id));
            }
            Some(Went::Other(Step::AbilityOff(id))) => {
                draft.abilities.remove(id);
            }
            _ => {}
        }
        draft.write(&self.fonso.id, &self.fonso.computer)
    }

    // Reading

    fn shows_tab(&mut self) {
        if !self.is_open {
            return;
        }
        if self.tab == Tab::Flows && self.running == RunningFlows::NotRead {
            self.orders.push(Order::ReadFlows);
        }
        if self.tab == Tab::Memory && self.fonso.project == InProject::None {
            self.reading.memory = Some(Memory::NoProject);
        }
        if let Some(what) = self.reading.of_tab(self.tab) {
            self.reading.lanes().want(what);
        }
        if self.tab == Tab::Abilities
            && let Some(abilities) = &self.reading.abilities
        {
            let on = abilities.rows.iter().filter(|row| row.access == Access::On);
            let ids: Vec<Arc<str>> = on.map(|row| row.id.clone()).collect();
            for id in ids {
                self.reading.lanes().want(What::Choices(id));
            }
        }
    }

    fn belongs(&mut self, project: InProject, chat: Option<Chat>) {
        if (&self.fonso.project, &self.fonso.chat) == (&project, &chat) {
            return;
        }
        (self.fonso.project, self.fonso.chat) = (project, chat);
        self.reading.belongs(&self.fonso);
        if self.tab == Tab::Memory {
            self.shows_tab();
        }
    }

    /// A draft from before the end of the app is only good again when it was compared with the computer.
    fn reads_for_the_draft(&mut self) {
        for what in self.uncompared.clone() {
            self.reading.lanes().want(what);
        }
    }

    fn renew_what_is_shown(&mut self) {
        self.reading.lanes().renew(What::Configuration);
        for tab in Tab::ALL {
            let Some(what) = self.reading.of_tab(tab) else {
                continue;
            };
            match tab == self.tab {
                true => self.reading.lanes().renew(what),
                false => self.reading.lanes().mark_old(what),
            }
        }
        self.reads_for_the_draft();
    }

    fn notice(&mut self, body: &[u8]) {
        let Some((has_changed, revision)) = crate::reading::answers::notice(body, &self.fonso.id)
        else {
            return;
        };
        if has_changed || revision.is_none() {
            return self.renew_what_is_shown();
        }
        // The first notice of a watch only says where things stood when it began. Most often the page knows it already.
        if self.reading.is_out(&What::Configuration) {
            self.first_notice = revision;
        } else if self.revision() != revision {
            self.renew_what_is_shown();
        }
    }

    fn again(&mut self) {
        if !self.is_open || !self.is_in_front {
            return;
        }
        let shown = self.reading.of_tab(self.tab);
        for what in self.reading.failed() {
            let is_needed = match &what {
                What::Configuration => true,
                What::Choices(id) => {
                    self.draft.abilities.contains_key(id) || self.open.contains(id)
                }
                What::PackInUse => self.tab == Tab::Memory,
                What::Plugins if !self.draft.plugins.is_empty() => true,
                What::Abilities if !self.draft.abilities.is_empty() => true,
                what => Some(what) == shown.as_ref() || self.uncompared.contains(what),
            };
            if is_needed {
                // The pack in use is only asked for after the project.
                let what = if what == What::PackInUse {
                    What::Pack
                } else {
                    what
                };
                self.reading.lanes().renew(what);
            }
        }
        if self.doubts.iter().any(|it| matches!(it, Doubt::Item(_))) {
            self.reading.lanes().renew(What::Configuration);
        }
        if !self.leaving.is_empty() || self.doubts.iter().any(|it| matches!(it, Doubt::Plugin(_))) {
            self.reading.lanes().renew(What::Plugins);
        }
        if self.doubts.iter().any(|it| matches!(it, Doubt::Ability(_))) {
            self.reading.lanes().renew(What::Abilities);
        }
    }

    pub(crate) fn revision(&self) -> Option<i64> {
        self.reading.configuration.as_ref()?.revision
    }

    /// The computer has said nothing to the last question what the Fonso is made of.
    pub(crate) fn is_silent(&self) -> bool {
        self.reading.trouble(&What::Configuration) == Some(&crate::reading::Trouble::NoAnswer)
    }

    fn heard(&mut self, id: AskId, came: &Came<'_>, now: Millis) {
        if let Some(saving) = &mut self.saving
            && saving.revoke_read.take_if(|asked| *asked == id).is_some()
        {
            return self.heard_for_revoke(came);
        }
        if let Some(sharing) = self.sharing()
            && sharing.heard(id, came)
        {
            if sharing.has_everything() {
                self.is_prepared();
            }
            return;
        }
        // While a step of a save is out, nothing that is read says how things stand after it. It's read again when the save is
        // through.
        let what = self.reading.what_is(id);
        if let Some(saving) = self
            .saving
            .as_mut()
            .filter(|saving| !saving.is_reading_back)
            && let Some(what) = what.as_ref().filter(|what| what.is_changed_by_a_save())
        {
            saving.touched.insert(what.clone());
            self.reading.lanes().ignore(id);
            return;
        }
        let before = self.reading.plugins.clone();
        let Some(news) = self.reading.heard(id, came, now) else {
            return;
        };
        match news {
            News::Configuration => self.has_a_configuration(),
            News::Plugins => self.has_plugins(before),
            News::Abilities => self.has_abilities(),
            News::Choices(id) => self.has_choices(&id),
            News::Trouble(What::Choices(id)) => {
                let is_starting = self.starting.remove(&id);
                if let Some(trouble) = self.reading.trouble(&What::Choices(id.clone()))
                    && (is_starting
                        || self.open.contains(&id)
                        || self.draft.abilities.contains_key(&id))
                {
                    let note = AbilityNote::NotRead(trouble.clone());
                    self.ability_notes.insert(id, note);
                }
            }
            News::Moving => self.runs(Place::Moving),
            News::Elsewhere => self.runs(Place::Elsewhere),
            News::Trouble(_) | News::Other => {}
        }
        // The workers and the memory are also read while a step is out, and that ends nothing.
        let saving = self.saving.as_mut().filter(|saving| saving.is_reading_back);
        if let (Some(saving), Some(what)) = (saving, what) {
            saving.reads_back.remove(&what);
            if saving.reads_back.is_empty() {
                self.save_is_through();
            }
        }
    }

    fn has_a_configuration(&mut self) {
        if self.place == Place::Moving && !self.the_list_says_moving {
            // The move was given up.
            self.place = Place::Here;
        }
        let Some(now) = &self.reading.configuration else {
            return;
        };
        // A flow in doubt whose row says that it's on is saved or still being set up, and only the answer to its request can tell.
        let is_on = |request: &Request| {
            let packages = request.items.keys().filter_map(|item| match item {
                Item::Flow(package) => now.flow(package),
                _ => None,
            });
            request.goes_alone && packages.into_iter().any(|flow| flow.checked)
        };
        let (on, unfinished): (Vec<Request>, _) =
            (std::mem::take(&mut self.unfinished).into_iter()).partition(is_on);
        self.unfinished = unfinished;
        let starts_waiting = !on.is_empty();
        for item in on.iter().flat_map(|request| request.items.keys()) {
            self.doubts.remove(&Doubt::Item(item.clone()));
        }
        self.being_set_up.extend(on);
        let waits: Vec<Item> = (self.being_set_up.iter())
            .flat_map(|request| request.items.keys().cloned())
            .collect();
        // The person can also want a flow whose request never went in this save, while one from before an end of the app still sets it
        // up. Because its row says that it's on, the change leaves the draft, but nobody may call it saved.
        let is_only_on_its_row = self.draft.items.iter().any(|(item, changed)| {
            let Item::Flow(package) = item else {
                return false;
            };
            changed.change == Change::Flow(true)
                && !waits.contains(item)
                && (now.flow(package)).is_some_and(|flow| flow.is_extra && flow.checked)
        });
        if is_only_on_its_row && let Some(saving) = &mut self.saving {
            saving.has_failed = true;
        }
        let fallen = self.draft.compare_items(now, &waits);
        self.uncompared.remove(&What::Configuration);
        // One that names an older revision can't be done any more.
        self.unfinished
            .retain(|request| Some(request.revision) == now.revision);
        let is_behind = self.first_notice.take() > now.revision;
        if starts_waiting {
            self.says(Said::BeingSetUp);
        }
        self.has_fallen(fallen);
        if is_behind {
            self.reading.lanes().renew(What::Configuration);
        }
    }

    fn has_fallen(&mut self, fallen: Fallen) {
        if fallen != Fallen::default()
            && let Some(saving) = &mut self.saving
        {
            // It left the draft after a doubt, and not because it was saved.
            saving.has_failed = true;
        }
        if fallen.skills {
            self.says(Said::SkillsChanged);
        }
        if fallen.locked {
            self.says(Said::RowLocked);
        }
        if !fallen.names.is_empty() {
            let mut names = fallen.names;
            // Several lists can take something out of the draft, one after the other.
            self.said.retain_mut(|said| match said {
                Said::FellOut(before) => {
                    names.splice(0..0, std::mem::take(before));
                    false
                }
                _ => true,
            });
            self.says(Said::FellOut(names));
        }
    }

    pub(crate) fn says(&mut self, said: Said) {
        if !self.said.contains(&said) {
            self.said.push(said);
        }
    }

    fn has_plugins(&mut self, before: Option<Plugins>) {
        let Some(now) = self.reading.plugins.clone() else {
            return;
        };
        self.plugin_notes.retain(|package, _| {
            let old = before.as_ref().and_then(|before| before.sole(package));
            old.is_some() && old == now.sole(package)
        });
        let changed: Vec<(Arc<str>, bool)> = (self.draft.plugins.iter())
            .map(|(package, wish)| (package.clone(), wish.on))
            .collect();
        let fallen = self.draft.compare_plugins(&now);
        for (package, on) in changed {
            let has_fallen = !self.draft.plugins.contains_key(&package);
            let is_so = now
                .sole(&package)
                .is_some_and(|row| row.access == if on { Access::On } else { Access::Off });
            if has_fallen && !is_so {
                self.plugin_notes.insert(package, PluginNote::HasChanged);
            }
        }
        self.uncompared.remove(&What::Plugins);
        self.has_fallen(fallen);
        for (package, leaving) in std::mem::take(&mut self.leaving) {
            let row = now.sole(&package).filter(|row| row.problem.is_none());
            match row {
                // Without every row readable, there could be another one of it that is still on.
                Some(row) if row.access == Access::Off && now.unreadable == 0 => {}
                Some(row) if *row == leaving.row => match &leaving.phase {
                    // The computer has it on its list of things to do, and that can take a while.
                    LeavingPhase::Pending(_) => {
                        self.leaving.insert(package, leaving);
                    }
                    _ => {
                        self.plugin_notes
                            .insert(package.clone(), PluginNote::StillOn);
                        if !leaving.is_discarded {
                            let row = leaving.row;
                            self.draft
                                .plugins
                                .insert(package, PluginWish { on: false, row });
                        }
                    }
                },
                // It's on again under another permission. That is the decision of somebody else.
                Some(row) if row.access == Access::On => {
                    if let Some(saving) = &mut self.saving {
                        saving.has_failed = true;
                    }
                    self.plugin_notes.insert(package, PluginNote::StillOn);
                }
                None if now.rows.iter().all(|row| row.package != package)
                    && now.unreadable == 0 => {}
                _ => {
                    self.leaving.insert(package, leaving);
                }
            }
        }
    }

    fn has_abilities(&mut self) {
        let Some(now) = self.reading.abilities.clone() else {
            return;
        };
        let fallen = self.draft.compare_abilities(&now);
        self.uncompared.remove(&What::Abilities);
        self.has_fallen(fallen);
        let can_be_on = |id: &Arc<str>| now.find(id).is_some_and(|row| row.unavailable.is_none());
        self.starting.retain(can_be_on);
        self.choose_anew.retain(can_be_on);
        self.open.retain(can_be_on);
        self.ability_notes.retain(|id, note| {
            now.find(id).is_some_and(|row| match note {
                AbilityNote::ChangesStillOff => {
                    self.saving.is_some() && row.access == Access::On && row.changes == Some(false)
                }
                _ => true,
            })
        });
        self.choosing.retain(|id, _| now.find(id).is_some());
        for row in &now.rows {
            let is_on = row.access == Access::On;
            if !is_on {
                self.reading.choices.remove(&row.id);
            }
            let wish = self.draft.abilities.get(&row.id);
            let is_wanted = wish.is_some_and(|wish| wish.grant.is_some());
            if !is_wanted && !is_on {
                self.choosing.remove(&row.id);
            }
            let what = What::Choices(row.id.clone());
            if is_wanted || (is_on && self.tab == Tab::Abilities) {
                self.reading.lanes().renew(what);
            } else if is_on {
                self.reading.lanes().mark_old(what);
            }
        }
    }

    fn has_choices(&mut self, id: &Arc<str>) {
        let (Some(row), Some(choices)) = (
            (self.reading.abilities.as_ref())
                .and_then(|abilities| abilities.find(id))
                .cloned(),
            self.reading.choices.get(id).cloned(),
        ) else {
            return;
        };
        if matches!(self.ability_notes.get(id), Some(AbilityNote::NotRead(_))) {
            self.ability_notes.remove(id);
        }
        let choices = Arc::new(choices);
        let saved = choices.picks.clone().unwrap_or_default();
        if self.starting.remove(id) {
            let choosing = Choosing::new(choices, &saved, true);
            self.open_alone(id);
            return self.wants(
                &row,
                choosing,
                row.changes.map(|on| on && row.access == Access::On),
            );
        }
        let is_anew = self.choose_anew.remove(id);
        let grant = self
            .draft
            .abilities
            .get(id)
            .and_then(|wish| wish.grant.clone());
        let Some(grant) = grant else {
            self.choosing
                .insert(id.clone(), Choosing::new(choices, &saved, false));
            return;
        };
        // The answer was lost, and this is what was sent. The list alone doesn't say it, because an ability can be on with another
        // choice.
        let is_there = row.access == Access::On
            && row.changes == grant.changes
            && Choosing::is_same(&saved, &grant.picks);
        if is_there && self.doubts.contains(&Doubt::Ability(id.clone())) {
            self.draft.abilities.remove(id);
            self.choosing
                .insert(id.clone(), Choosing::new(choices, &saved, false));
            return;
        }
        // A choice counts only for what it was made from.
        let is_same_reach = grant.reach_digest == choices.reach_digest;
        let picks = match is_same_reach && !is_anew {
            true => grant.picks.clone(),
            false => Picks::new(),
        };
        let choosing = Choosing::new(choices, &picks, false);
        let is_as_chosen = Choosing::is_same(&choosing.picks(), &grant.picks);
        self.wants(&row, choosing, grant.changes);
        if is_as_chosen {
            return;
        }
        if self.draft.abilities.contains_key(id) {
            self.open.insert(id.clone());
            // Why it wasn't saved says more, and comes from the same change.
            (self.ability_notes.entry(id.clone())).or_insert(AbilityNote::ChooseAgain);
        } else {
            // Something that the person had picked isn't offered any more, and the picks that are left are those that the computer
            // already has. So nothing remains to be saved, and nothing of the change was saved either.
            self.has_fallen(Fallen {
                names: vec![row.title.clone()],
                ..Fallen::default()
            });
        }
    }

    /// The choice of an ability is this one now. If that is what the computer has, it's no change.
    fn wants(&mut self, row: &Ability, choosing: Choosing, changes: Option<bool>) {
        let picks = choosing.picks();
        let saved = choosing.choices.picks.clone().unwrap_or_default();
        if row.access == Access::On && changes == row.changes && Choosing::is_same(&picks, &saved) {
            self.draft.abilities.remove(&row.id);
        } else {
            let grant = Grant {
                reach_digest: choosing.choices.reach_digest.clone(),
                picks,
                changes,
            };
            let wish = AbilityWish {
                name: row.title.clone(),
                grant: Some(grant),
            };
            self.draft.abilities.insert(row.id.clone(), wish);
        }
        self.choosing.insert(row.id.clone(), choosing);
    }

    fn open_alone(&mut self, id: &Arc<str>) {
        // Those that have to be chosen anew stay open together until that's done.
        let notes = &self.ability_notes;
        self.open.retain(|open| notes.contains_key(open));
        self.open.insert(id.clone());
    }

    // Taps

    /// Whether anything can be changed at the moment.
    pub(crate) fn can_be_changed(&self) -> bool {
        self.saving.is_none() && self.place == Place::Here && !self.is_silent()
    }

    fn tap(&mut self, tap: Tap) {
        let is_other = match tap {
            Tap::Tool { tag, on } => self.edits(&tag, |_, change| change.checked = Some(on)),
            Tap::Way { tag, way } => self.edits(&tag, |_, change| change.way = Some(way)),
            Tap::ServedBy { tag, service } => self.edits(&tag, |tool, change| {
                if change.served_by.as_ref().or(tool.served_by.as_ref()) != Some(&service) {
                    change.served_by = Some(service);
                    change.unticked = None;
                }
            }),
            Tap::Single { tag, name, on } => self.edits(&tag, |tool, change| {
                let tools = tool.tools_of(change.served_by.as_ref()).unwrap_or_default();
                let mut unticked = change.unticked.take().unwrap_or_else(|| unticked_of(tools));
                if on {
                    unticked.remove(&name);
                } else {
                    unticked.insert(name);
                }
                change.unticked = Some(unticked);
            }),
            Tap::Flow { package, on } => {
                let is_held = (self.being_set_up.iter())
                    .any(|request| request.items.contains_key(&Item::Flow(package.clone())));
                let is_other = !is_held
                    && self.items_can_be_changed(|draft, now| draft.switch_flow(now, &package, on));
                if is_other {
                    self.flow_notes.remove(&package);
                }
                is_other
            }
            Tap::Skill { id, wish, list } => {
                self.items_can_be_changed(|draft, now| draft.choose_skill(now, &id, wish, &list))
            }
            Tap::Plugin { package, on } => self.switches_plugin(&package, on),
            Tap::Ability { id, on } => self.switches_ability(&id, on),
            Tap::AbilityChanges { id, on } => self.switches_changes(&id, on),
            Tap::Pick {
                ability,
                section,
                id,
            } => self.picks(&ability, &section, &id),
        };
        if is_other {
            // Whatever was said before was about other changes. Only what is still true stays.
            self.said.retain(|said| {
                matches!(
                    said,
                    Said::Changed | Said::SkillsChanged | Said::BeingSetUp | Said::NotKnown
                )
            });
        }
    }

    fn edits(
        &mut self,
        tag: &str,
        edit: impl FnOnce(&Tool, &mut crate::draft::ToolChange),
    ) -> bool {
        self.items_can_be_changed(|draft, now| draft.edit_tool(now, tag, edit))
    }

    /// Without a revision nothing of it could be saved.
    fn items_can_be_changed(
        &mut self,
        change: impl FnOnce(&mut Draft, &Configuration) -> bool,
    ) -> bool {
        let now = self.reading.configuration.as_ref();
        let now = now.filter(|now| now.revision.is_some());
        now.is_some_and(|now| change(&mut self.draft, now))
    }

    /// Whether the check box of this plugin can be changed.
    pub(crate) fn can_switch_plugin(&self, row: &Plugin) -> bool {
        let is_the_one = |wish: &PluginWish| wish.row == *row;
        self.reading.trouble(&What::Plugins).is_none()
            && row.can_be_switched()
            && !self.leaving.contains_key(&row.package)
            && self.draft.plugins.get(&row.package).is_none_or(is_the_one)
    }

    fn switches_plugin(&mut self, package: &Arc<str>, on: bool) -> bool {
        let row = (self.reading.plugins.as_ref()).and_then(|plugins| plugins.sole(package));
        let Some(row) = row.filter(|row| self.can_switch_plugin(row)).cloned() else {
            return false;
        };
        let is_other = self.draft.switch_plugin(&row, on);
        if is_other {
            self.plugin_notes.remove(package);
        }
        is_other
    }

    /// Whether the check box of this ability can be changed. One that can't be used can still be turned off.
    pub(crate) fn can_switch_ability(&self, row: &Ability) -> bool {
        self.reading.trouble(&What::Abilities).is_none()
            && matches!(row.access, Access::On | Access::Off)
            && (row.unavailable.is_none() || self.is_ability_on(row))
    }

    /// Whether its check box is checked, with what is changed and not saved.
    pub(crate) fn is_ability_on(&self, row: &Ability) -> bool {
        match self.draft.abilities.get(&row.id) {
            Some(wish) => wish.grant.is_some(),
            None => self.starting.contains(&row.id) || row.access == Access::On,
        }
    }

    pub(crate) fn chosen_changes(&self, row: &Ability) -> Option<bool> {
        row.changes.map(|saved| {
            self.draft
                .abilities
                .get(&row.id)
                .and_then(|wish| wish.grant.as_ref()?.changes)
                .unwrap_or(saved)
        })
    }

    pub(crate) fn can_edit_changes(&self, row: &Ability) -> bool {
        self.can_switch_ability(row)
            && row.unavailable.is_none()
            && row.changes.is_some()
            && self.is_ability_on(row)
            && !self.starting.contains(&row.id)
            && !self.choose_anew.contains(&row.id)
            && self.choosing.contains_key(&row.id)
    }

    fn switches_changes(&mut self, id: &Arc<str>, on: bool) -> bool {
        let row = self
            .reading
            .abilities
            .as_ref()
            .and_then(|rows| rows.find(id));
        let Some(row) = row.filter(|row| self.can_edit_changes(row)).cloned() else {
            return false;
        };
        let Some(choosing) = self.choosing.get(id).cloned() else {
            return false;
        };
        if self.chosen_changes(&row) == Some(on) {
            return false;
        }
        self.ability_notes.remove(id);
        self.wants(&row, choosing, Some(on));
        true
    }

    fn switches_ability(&mut self, id: &Arc<str>, on: bool) -> bool {
        let row = (self.reading.abilities.as_ref()).and_then(|abilities| abilities.find(id));
        let Some(row) = row.filter(|row| self.can_switch_ability(row)).cloned() else {
            return false;
        };
        if self.is_ability_on(&row) == on || (on && row.unavailable.is_some()) {
            return false;
        }
        self.ability_notes.remove(id);
        self.starting.remove(id);
        self.choose_anew.remove(id);
        self.open.remove(id);
        let was_on = row.access == Access::On;
        if on == was_on {
            self.draft.abilities.remove(id);
            match self.reading.choices.get(id).filter(|_| was_on) {
                // The choice that wasn't saved is gone, too.
                Some(choices) => {
                    let saved = choices.picks.clone().unwrap_or_default();
                    let choosing = Choosing::new(Arc::new(choices.clone()), &saved, false);
                    self.choosing.insert(id.clone(), choosing);
                }
                None => {
                    self.choosing.remove(id);
                }
            }
        } else if on {
            // The person has to see first what it may reach. Only then it's a change.
            self.starting.insert(id.clone());
            self.open_alone(id);
            self.reading.lanes().renew(What::Choices(id.clone()));
        } else {
            let wish = AbilityWish {
                name: row.title.clone(),
                grant: None,
            };
            self.draft.abilities.insert(id.clone(), wish);
        }
        true
    }

    fn picks(&mut self, id: &Arc<str>, section: &str, choice: &str) -> bool {
        let row = (self.reading.abilities.as_ref()).and_then(|abilities| abilities.find(id));
        let Some(row) = row.filter(|row| row.unavailable.is_none()).cloned() else {
            return false;
        };
        let is_readable = self.reading.trouble(&What::Abilities).is_none();
        // While its choices are being read, none stand on the screen. There can still be some from an earlier time.
        if !is_readable || !self.is_ability_on(&row) || self.starting.contains(id) {
            return false;
        }
        let Some(mut choosing) = self.choosing.get(id).cloned() else {
            return false;
        };
        if !choosing.pick(choice, section) {
            return false;
        }
        self.ability_notes.remove(id);
        self.wants(&row, choosing, self.chosen_changes(&row));
        true
    }

    fn opens_ability(&mut self, id: Arc<str>, is_open: bool) {
        let row = (self.reading.abilities.as_ref()).and_then(|abilities| abilities.find(&id));
        let can_open = row.is_some_and(|row| row.unavailable.is_none() && self.is_ability_on(row));
        if !is_open {
            self.open.remove(&id);
        } else if can_open {
            self.open_alone(&id);
            self.reading.lanes().want(What::Choices(id));
        }
    }

    fn discard(&mut self) {
        if self.saving.is_some() {
            return;
        }
        self.throw_away();
        self.said.clear();
        self.being_set_up.clear();
    }

    fn throw_away(&mut self) {
        self.draft = Draft::default();
        self.uncompared.clear();
        self.unfinished.clear();
        self.doubts.clear();
        self.starting.clear();
        self.choose_anew.clear();
        self.open.clear();
        self.searches.clear();
        self.flow_notes.clear();
        self.plugin_notes.clear();
        self.ability_notes.clear();
        for leaving in self.leaving.values_mut() {
            leaving.is_discarded = true;
        }
        self.choosing.clear();
        for (id, choices) in &self.reading.choices {
            let saved = choices.picks.clone().unwrap_or_default();
            let choosing = Choosing::new(Arc::new(choices.clone()), &saved, false);
            self.choosing.insert(id.clone(), choosing);
        }
    }

    fn runs(&mut self, place: Place) {
        if self.place == Place::Elsewhere || self.place == place {
            return;
        }
        match place {
            Place::Here => {
                // The page can be changed again once the computer has said what it has.
                self.reading.lanes().renew(What::Configuration);
            }
            Place::Moving => {
                self.place = place;
                self.stop_saving();
            }
            Place::Elsewhere => {
                self.place = place;
                self.stop_saving();
                // Plugins and abilities belong to the computer, so nothing of the draft means the same there.
                self.throw_away();
                self.leaving.clear();
                self.being_set_up.clear();
                self.said.clear();
            }
        }
    }

    // Saving

    /// What is out is settled as always, and nothing after it begins.
    fn stop_saving(&mut self) {
        if self.sharing().is_some() {
            return self.drops_the_sheet();
        }
        let Some(saving) = &mut self.saving else {
            return;
        };
        saving.is_stopped = true;
        saving.changed.clear();
        if std::mem::take(&mut saving.is_waiting) {
            // They would have gone again in a moment.
            let packages = saving.save.takes_signed();
            saving.has_failed = true;
            saving.save.stop();
            self.were_not_turned_on(packages, Some(SIGNER_UNKNOWN.into()), &Detail::default());
            return self.goes_on();
        }
        saving.save.stop();
        if saving.revoke_read.take().is_some() {
            self.goes_on();
        }
    }

    /// The app has left the front. A sheet can wait there, but a check of the person can't, and steps never begin unseen.
    fn nobody_looks(&mut self) {
        match self.sharing() {
            Some(sharing) if sharing.sheet().is_some() => {
                let sign = sharing.takes_the_check_back();
                self.orders.extend(sign.map(Order::EndSign));
            }
            _ => self.stop_saving(),
        }
    }

    pub(crate) fn has_sent_a_step(&self) -> bool {
        (self.saving.as_ref()).is_some_and(|saving| saving.before.is_none())
    }

    // Plugins for all computers

    fn sharing(&mut self) -> Option<&mut Sharing> {
        self.saving.as_mut()?.sharing.as_mut()
    }

    pub(crate) fn sheet(&self) -> Option<&SignSheet> {
        self.saving.as_ref()?.sharing.as_ref()?.sheet()
    }

    /// Asks what it would be to turn these on for all computers.
    fn prepares(&mut self, packages: Vec<Arc<str>>, has_changed: bool) {
        let lanes = self.reading.lanes();
        let asked = packages.into_iter().map(|it| (lanes.number(), it));
        let (sharing, reads) = Sharing::new(&self.fonso.id, asked.collect(), has_changed);
        self.orders.extend(reads.into_iter().map(Order::Read));
        if let Some(saving) = &mut self.saving {
            saving.sharing = Some(sharing);
        }
    }

    /// The computer has said of each plugin what it would be.
    fn is_prepared(&mut self) {
        self.last_sheet += 1;
        let Some(saving) = &mut self.saving else {
            return;
        };
        let Some(sharing) = &mut saving.sharing else {
            return;
        };
        let turned = sharing.turns(self.last_sheet, self.names.as_ref());
        let has_a_sheet = sharing.sheet().is_some();
        let mut is_silent = false;
        for (package, its) in turned {
            match its {
                Turned::OnlyHere => {
                    saving.save.turns_on(&package, None);
                    if has_a_sheet {
                        self.only_here.insert(package);
                    }
                }
                Turned::OnTheSheet => {}
                Turned::Not(note) => {
                    saving.save.leaves_out(&package);
                    saving.has_failed = true;
                    is_silent |= matches!(&note, PluginNote::NotSaved(why) if why.code.is_none());
                    self.plugin_notes.insert(package, note);
                }
            }
        }
        if !has_a_sheet {
            saving.sharing = None;
        }
        if is_silent {
            self.says(Said::NotSaved);
        }
        if !has_a_sheet {
            self.goes_on();
        }
    }

    /// The person has closed the sheet, or it can't stay. What was on it stays marked, and so does everything that hasn't gone yet.
    fn drops_the_sheet(&mut self) {
        let Some(saving) = &mut self.saving else {
            return;
        };
        let sign = (saving.sharing.take()).and_then(|mut its| its.takes_the_check_back());
        self.orders.extend(sign.map(Order::EndSign));
        saving.is_stopped = true;
        saving.changed.clear();
        saving.save.stop();
        self.goes_on();
    }

    /// Nothing has gone out, so nothing has to be read back. What the page has said before is still true.
    fn ends_without_a_step(&mut self) {
        self.only_here.clear();
        let Some(saving) = self.saving.take() else {
            return;
        };
        if let Some(before) = saving.before {
            let notes = std::mem::replace(&mut self.plugin_notes, before.plugin_notes);
            self.plugin_notes.extend(notes);
            let said = std::mem::replace(&mut self.said, before.said);
            self.said.retain(|said| *said != Said::Saved);
            for said in said {
                self.says(said);
            }
            self.flow_notes = before.flow_notes;
            self.ability_notes = before.ability_notes;
            self.doubts = before.doubts;
        }
        // These have come meanwhile, and nobody has read them.
        for what in saving.touched {
            self.reading.lanes().renew(what);
        }
    }

    fn were_not_turned_on(
        &mut self,
        packages: Vec<Arc<str>>,
        code: Option<Arc<str>>,
        detail: &Detail,
    ) {
        for package in packages {
            let note = not_saved(code.clone(), detail, true);
            self.plugin_was_not_saved(&package, true, note);
        }
    }

    /// Sends the all-computers revoke or skips it without affecting later steps of the save.
    fn heard_for_revoke(&mut self, came: &Came<'_>) {
        let Some(saving) = &mut self.saving else {
            return;
        };
        let Some(permission) = saving.save.to_locate() else {
            return;
        };
        let found = match came {
            Came::Answer(body) => revoke_all_params(PLEXUS, permission, body),
            Came::NoAnswer | Came::Refused { .. } => Err(CannotRevokeAll::NotListed),
        };
        let error = found.as_ref().err().copied();
        let Some(package) = saving.save.located(found.ok()) else {
            return;
        };
        if let Some(error) = error {
            saving.has_failed = true;
            let note = match error {
                CannotRevokeAll::NotListed => {
                    self.plugin_ended(&package, false, Became::NotSent);
                    return self.goes_on();
                }
                CannotRevokeAll::NotOffered => PluginNote::CannotRevokeAll,
                CannotRevokeAll::UnclearTarget => PluginNote::UnclearRevokeTarget,
            };
            self.draft.plugins.remove(&package);
            self.plugin_notes.insert(package, note);
        }
        self.goes_on();
    }

    /// Two refusals of a signed permission aren't its end. Says whether this was one of them.
    fn has_a_way_on(&mut self, went: &Went, became: &Became) -> bool {
        let (Went::Other(step), Became::Refused { code, detail }) = (went, became) else {
            return false;
        };
        let Step::PluginOn {
            package,
            signed: Some(_),
        } = step
        else {
            return false;
        };
        let Some(saving) = self.saving.as_mut().filter(|saving| !saving.is_stopped) else {
            return false;
        };
        match &**code {
            // The service has done nothing, so the same bytes are no second yes.
            SIGNER_UNKNOWN => {
                let Some(pause) = PAUSES.get(saving.tries) else {
                    return false;
                };
                saving.tries += 1;
                saving.is_waiting = true;
                saving.save.again(step.clone());
                self.orders.push(Order::Wait(*pause));
            }
            GRANT_CHANGED => {
                saving.changed.push(package.clone());
                let note = not_saved(Some(code.clone()), detail, true);
                self.plugin_was_not_saved(package, true, note);
            }
            _ => return false,
        }
        true
    }

    fn publish_ended(&mut self, packages: Vec<Arc<str>>, became: Became) {
        if let Some(saving) = &mut self.saving
            && !matches!(became, Became::Saved { .. })
        {
            // They are in the hands of nobody who could make them count.
            saving.save.takes_signed();
        }
        match became {
            Became::Refused { code, detail } => {
                self.were_not_turned_on(packages, Some(code), &detail);
            }
            Became::NotSent => {
                self.were_not_turned_on(packages, None, &Detail::default());
                self.says(Said::NotSaved);
            }
            Became::NotKnown => {
                for package in packages {
                    self.plugin_notes
                        .insert(package.clone(), PluginNote::NotKnown);
                    self.doubts.insert(Doubt::Plugin(package));
                }
                self.says(Said::NotKnown);
            }
            Became::Saved { .. }
            | Became::BeingSetUp
            | Became::StillInDoubt { .. }
            | Became::TurnedOff
            | Became::Pending { .. }
            | Became::Moving
            | Became::Elsewhere => {}
        }
    }

    fn save(&mut self, key: u128) {
        if !self.can_save() {
            return;
        }
        let (Some(now), Some(revision)) = (&self.reading.configuration, self.revision()) else {
            return;
        };
        let mut steps = Vec::new();
        steps.extend(self.being_set_up.iter().cloned().map(Step::Repeat));
        if self.hold().is_none() {
            steps.extend(self.steps(now));
        }
        let plugins = steps.iter().filter_map(|step| match step {
            Step::PluginOn { package, .. } => Some(package.clone()),
            _ => None,
        });
        let plugins: Vec<Arc<str>> = plugins.collect();
        self.only_here.clear();
        let before = Before {
            said: std::mem::take(&mut self.said),
            flow_notes: std::mem::take(&mut self.flow_notes),
            plugin_notes: std::mem::take(&mut self.plugin_notes),
            ability_notes: std::mem::take(&mut self.ability_notes),
            doubts: std::mem::take(&mut self.doubts),
        };
        let unfinished = (self.unfinished.iter().chain(&self.being_set_up))
            .cloned()
            .collect();
        self.saving = Some(Saving {
            save: Save::new(self.fonso.id.clone(), steps, revision, key, unfinished),
            has_failed: false,
            reads_back: BTreeSet::new(),
            touched: BTreeSet::new(),
            is_reading_back: false,
            sharing: None,
            revoke_read: None,
            before: Some(before),
            changed: Vec::new(),
            tries: 0,
            is_waiting: false,
            is_stopped: false,
        });
        if plugins.is_empty() {
            self.goes_on();
        } else {
            self.prepares(plugins, false);
        }
    }

    /// Everything in the draft as steps, in the order in which they go: the configuration, the flows that go alone, the plugins that
    /// are turned on, those that are turned off, the abilities that are turned on or chosen anew, and those that are turned off.
    fn steps(&self, now: &Configuration) -> Vec<Step> {
        let waits: BTreeSet<&Item> = (self.being_set_up.iter())
            .flat_map(|request| request.items.keys())
            .collect();
        let mut together = BTreeMap::new();
        let mut alone = Vec::new();
        for (item, changed) in &self.draft.items {
            if waits.contains(item) {
                continue;
            }
            let goes_alone = match (item, &changed.change) {
                (Item::Flow(package), Change::Flow(true)) => {
                    now.flow(package).is_some_and(|flow| flow.is_extra)
                }
                _ => false,
            };
            if goes_alone {
                alone.push(BTreeMap::from([(item.clone(), changed.change.clone())]));
            } else {
                together.insert(item.clone(), changed.change.clone());
            }
        }
        let mut steps = Vec::new();
        if !together.is_empty() {
            steps.push(Step::Configure(together, self.draft.skills_from().cloned()));
        }
        steps.extend(alone.into_iter().map(Step::AddFlow));

        let rows = self
            .reading
            .plugins
            .iter()
            .flat_map(|plugins| &plugins.rows);
        let switched: Vec<&PluginWish> = rows
            .filter_map(|row| self.draft.plugins.get(&row.package))
            .collect();
        let on = switched.iter().filter(|wish| wish.on);
        steps.extend(on.map(|wish| Step::PluginOn {
            package: wish.row.package.clone(),
            signed: None,
        }));
        steps.extend(switched.iter().filter(|wish| !wish.on).filter_map(|wish| {
            let permission = wish.row.permission.clone()?;
            Some(Step::PluginOff {
                package: wish.row.package.clone(),
                scope: if let Some(fleet) = &wish.row.fleet {
                    OffScope::all_computers(&permission, fleet)
                } else if wish.row.is_shared {
                    OffScope::Shared
                } else {
                    OffScope::Here
                },
                permission,
            })
        }));

        let abilities = self.reading.abilities.as_ref();
        let rows = abilities.iter().flat_map(|abilities| &abilities.rows);
        let wishes = rows.filter_map(|row| Some((&row.id, self.draft.abilities.get(&row.id)?)));
        let mut grants = Vec::new();
        let mut off = Vec::new();
        for (id, wish) in wishes {
            match &wish.grant {
                Some(grant) => grants.push((id.clone(), grant.clone())),
                None => off.push(Step::AbilityOff(id.clone())),
            }
        }
        if abilities.is_some_and(|abilities| abilities.at_once.is_some()) {
            if !grants.is_empty() {
                steps.push(Step::Abilities(grants));
            }
        } else {
            steps.extend(grants.into_iter().map(|grant| Step::Abilities(vec![grant])));
        }
        steps.extend(off);
        steps
    }

    /// Lets the next step go, or reads how things stand when there's none left.
    fn goes_on(&mut self) {
        let Some(saving) = &mut self.saving else {
            return;
        };
        if saving.sharing.is_some() || saving.is_waiting || saving.revoke_read.is_some() {
            return;
        }
        if saving.save.to_locate().is_some() {
            let id = self.reading.lanes().number();
            saving.revoke_read = Some(id);
            self.orders.push(Order::Read(Read {
                id,
                service: CINGULATE,
                operation: "permissions.list_all",
                params: "{}".into(),
                time: A_LIST,
            }));
            return;
        }
        let id = StepId(self.last_step + 1);
        if let Some((what, went)) = saving.save.next(id) {
            saving.before = None;
            saving.touched.insert(What::Configuration);
            self.last_step = id.0;
            if let Went::Other(Step::PluginOff { package, .. }) = went
                && let Some(wish) = self.draft.plugins.remove(package)
            {
                let leaving = Leaving {
                    row: wish.row,
                    phase: LeavingPhase::Out,
                    is_discarded: false,
                };
                self.leaving.insert(package.clone(), leaving);
            }
            self.orders.push(Order::Do(id, what));
            return;
        }
        if !saving.save.is_over() || saving.is_reading_back {
            return;
        }
        if saving.before.is_some() {
            return self.ends_without_a_step();
        }
        if !saving.changed.is_empty() {
            let packages = std::mem::take(&mut saving.changed);
            return self.prepares(packages, true);
        }
        saving.is_reading_back = true;
        let mut reads = std::mem::take(&mut saving.touched);
        reads.extend(self.reading.of_tab(self.tab).filter(|_| self.is_open));
        reads.extend(self.reading.lanes().void());
        for what in &reads {
            self.reading.lanes().renew(what.clone());
        }
        // The choices of an ability can take minutes, and nothing waits for them.
        reads.retain(|what| matches!(what, What::Configuration | What::Plugins | What::Abilities));
        saving.reads_back = reads;
    }

    fn ended(&mut self, id: StepId, end: &End<'_>) {
        let Some(saving) = &mut self.saving else {
            return;
        };
        let Some((went, became)) = saving.save.ended(id, end) else {
            return;
        };
        if self.has_a_way_on(&went, &became) {
            return self.goes_on();
        }
        let Some(saving) = &mut self.saving else {
            return;
        };
        // What is in doubt or still pending is told apart by the next reading.
        saving.has_failed |= matches!(
            became,
            Became::Refused { .. }
                | Became::StillInDoubt { .. }
                | Became::NotSent
                | Became::BeingSetUp
                | Became::Moving
                | Became::Elsewhere
        );
        saving.touched.insert(match &went {
            Went::Configure(_) => What::Configuration,
            Went::Other(Step::Publish(_) | Step::PluginOn { .. } | Step::PluginOff { .. }) => {
                What::Plugins
            }
            Went::Other(_) => What::Abilities,
        });
        if self.place == Place::Elsewhere {
            return self.goes_on();
        }
        match became {
            Became::Moving => {
                self.returns(&went);
                if let Went::Configure(request) = &went {
                    self.stays_in_doubt(request);
                }
                self.says(Said::Refused {
                    code: "agent_moving".into(),
                    reason: None,
                    reasons: None,
                });
                self.runs(Place::Moving);
            }
            Became::Elsewhere => self.runs(Place::Elsewhere),
            became => match went {
                Went::Configure(request) => self.configuration_ended(request, became),
                Went::Other(Step::Publish(publish)) => self.publish_ended(publish.packages, became),
                Went::Other(Step::PluginOn { package, signed }) => {
                    let is_shared = signed.is_some();
                    let is_unknown = matches!(&became, Became::Refused { code, .. } if **code == *SIGNER_UNKNOWN);
                    if is_shared
                        && is_unknown
                        && let Some(saving) = &mut self.saving
                    {
                        // The others were signed with the same key.
                        let others = saving.save.takes_signed();
                        let code = Some(SIGNER_UNKNOWN.into());
                        self.were_not_turned_on(others, code, &Detail::default());
                    }
                    let is_on = matches!(became, Became::Saved { .. });
                    self.plugin_ended(&package, true, became);
                    if is_on {
                        self.plugin_is_on(&package, is_shared);
                    }
                }
                Went::Other(Step::PluginOff { package, .. }) => {
                    self.plugin_ended(&package, false, became);
                }
                Went::Other(Step::Abilities(grants)) => self.grants_ended(&grants, became),
                Went::Other(Step::AbilityOff(id)) => self.ability_off_ended(&id, became),
                Went::Other(Step::Configure(..) | Step::AddFlow(_) | Step::Repeat(_)) => {}
            },
        }
        self.goes_on();
    }

    /// A plugin that wasn't turned off is marked again.
    fn returns(&mut self, went: &Went) {
        if let Went::Other(Step::PluginOff { package, .. }) = went
            && let Some(leaving) = self.leaving.remove(package)
        {
            let row = leaving.row;
            self.draft
                .plugins
                .insert(package.clone(), PluginWish { on: false, row });
        }
    }

    /// Marks the changes of a request again as those of which nobody knows whether they were done, if an earlier send of it is in
    /// doubt.
    fn stays_in_doubt(&mut self, request: &Request) {
        let mut unfinished = self.unfinished.iter();
        if unfinished.any(|old| old.params == request.params) {
            self.doubts
                .extend(request.items.keys().cloned().map(Doubt::Item));
        }
    }

    /// The answer to this request says what became of it, so it never goes again.
    fn is_settled(&mut self, request: &Request) {
        self.unfinished.retain(|old| old.params != request.params);
        self.being_set_up.retain(|old| old.params != request.params);
    }

    /// The computer has taken this request. So an older one about the same things, which nobody knew the end of, doesn't count any
    /// more: it names a revision that has passed.
    fn is_taken(&mut self, request: &Request) {
        self.is_settled(request);
        self.unfinished.retain(|old| {
            let mut items = old.items.keys();
            !items.all(|item| request.items.contains_key(item))
        });
    }

    fn configuration_ended(&mut self, request: Request, became: Became) {
        match became {
            Became::Saved { revision, .. } => {
                self.is_taken(&request);
                for item in request.items.keys() {
                    self.draft.items.remove(item);
                }
                if let Some(now) = &mut self.reading.configuration {
                    now.takes(&request.items);
                    now.revision = revision.or(now.revision);
                }
            }
            Became::BeingSetUp => {
                self.is_taken(&request);
                // From now on only the answer to this very request counts, whatever else was in it.
                self.being_set_up.push(Request {
                    goes_alone: true,
                    ..request
                });
                self.says(Said::BeingSetUp);
            }
            Became::Refused { code, detail } => {
                self.is_settled(&request);
                match &*code {
                    "configuration_changed" => self.says(Said::Changed),
                    "skill_inventory_stale" | "skill_source_unavailable" => {
                        // The choices were made from a list that isn't true any more.
                        self.draft.drop_skills();
                        self.says(Said::SkillsChanged);
                    }
                    _ => {}
                }
                if &*code != "configuration_changed" {
                    self.configuration_was_refused(&request, code, detail);
                }
            }
            Became::StillInDoubt { code, detail } => {
                self.stays_in_doubt(&request);
                self.configuration_was_refused(&request, code, detail);
            }
            Became::NotSent => {
                self.stays_in_doubt(&request);
                self.says(Said::NotSaved);
            }
            Became::NotKnown => {
                self.says(Said::NotKnown);
                let is_known = (self.unfinished.iter().chain(&self.being_set_up))
                    .any(|old| old.params == request.params);
                if !is_known {
                    self.unfinished.push(request.clone());
                }
                self.stays_in_doubt(&request);
            }
            Became::TurnedOff | Became::Pending { .. } | Became::Moving | Became::Elsewhere => {}
        }
    }

    /// Says why. A flow that went alone says it on its own row.
    fn configuration_was_refused(&mut self, request: &Request, code: Arc<str>, detail: Detail) {
        let mut items = request.items.iter();
        match (items.next(), items.next()) {
            (Some((Item::Flow(package), Change::Flow(true))), None) => {
                let note = not_saved(Some(code), &detail, true);
                self.flow_notes.insert(package.clone(), note);
            }
            _ => {
                self.says(Said::Refused {
                    code,
                    reason: detail.reason,
                    reasons: detail.reasons,
                });
            }
        }
    }

    fn plugin_ended(&mut self, package: &Arc<str>, on: bool, became: Became) {
        match became {
            Became::TurnedOff => {
                if let Some(leaving) = self.leaving.get_mut(package) {
                    leaving.phase = LeavingPhase::Taken;
                }
            }
            Became::Pending { message } => {
                if let Some(leaving) = self.leaving.get_mut(package) {
                    leaving.phase = LeavingPhase::Pending(message);
                }
            }
            Became::NotKnown => {
                match self.leaving.get_mut(package) {
                    Some(leaving) if !on => leaving.phase = LeavingPhase::NotKnown,
                    _ => {
                        self.doubts.insert(Doubt::Plugin(package.clone()));
                    }
                }
                self.says(Said::NotKnown);
                self.plugin_notes
                    .insert(package.clone(), PluginNote::NotKnown);
            }
            Became::Refused { code, detail } => {
                let note = not_saved(Some(code), &detail, on);
                self.plugin_was_not_saved(package, on, note);
            }
            Became::NotSent => {
                let note = not_saved(None, &Detail::default(), on);
                self.plugin_was_not_saved(package, on, note);
                self.says(Said::NotSaved);
            }
            Became::Saved { .. }
            | Became::BeingSetUp
            | Became::StillInDoubt { .. }
            | Became::Moving
            | Became::Elsewhere => {}
        }
    }

    fn plugin_is_on(&mut self, package: &Arc<str>, is_shared: bool) {
        self.draft.plugins.remove(package);
        // It can have one from a try before this one.
        self.plugin_notes.remove(package);
        let rows = (self.reading.plugins.iter_mut()).flat_map(|plugins| &mut plugins.rows);
        for row in rows.filter(|row| row.package == *package) {
            row.access = Access::On;
            row.is_shared = is_shared;
            // The computer doesn't say under which permission. Until the list does, it can't be turned off again.
            row.permission = None;
        }
    }

    fn plugin_was_not_saved(&mut self, package: &Arc<str>, on: bool, note: NotSaved) {
        if !on && let Some(leaving) = self.leaving.remove(package) {
            let row = leaving.row;
            self.draft
                .plugins
                .insert(package.clone(), PluginWish { on, row });
        }
        self.plugin_notes
            .insert(package.clone(), PluginNote::NotSaved(note));
    }

    fn grants_ended(&mut self, grants: &[(Arc<str>, Grant)], became: Became) {
        match became {
            Became::Saved { changes, .. } => {
                for ((id, grant), changes) in grants.iter().zip(changes) {
                    self.draft.abilities.remove(id);
                    self.set_access(id, Access::On, changes);
                    if grant.changes == Some(true) && changes == Some(false) {
                        self.ability_notes
                            .insert(id.clone(), AbilityNote::ChangesStillOff);
                        if let Some(saving) = &mut self.saving {
                            // A general "Saved" would also sound as if making changes was allowed.
                            saving.has_failed = true;
                        }
                    }
                    if let Some(choices) = self.reading.choices.get_mut(id) {
                        choices.picks = Some(grant.picks.clone());
                        let choosing =
                            Choosing::new(Arc::new(choices.clone()), &grant.picks, false);
                        self.choosing.insert(id.clone(), choosing);
                    }
                    self.open.remove(id);
                }
            }
            Became::Refused { code, detail } => self.grants_were_refused(grants, &code, &detail),
            Became::NotSent => {
                self.says(Said::NotSaved);
                for (id, _) in grants {
                    let note = not_saved(None, &Detail::default(), true);
                    self.ability_notes
                        .insert(id.clone(), AbilityNote::NotSaved(note));
                }
            }
            Became::NotKnown => {
                self.says(Said::NotKnown);
                for (id, _) in grants {
                    self.doubts.insert(Doubt::Ability(id.clone()));
                    self.ability_notes.insert(id.clone(), AbilityNote::NotKnown);
                }
            }
            Became::BeingSetUp
            | Became::StillInDoubt { .. }
            | Became::TurnedOff
            | Became::Pending { .. }
            | Became::Moving
            | Became::Elsewhere => {}
        }
    }

    /// A refusal can say that the result is in doubt, that the person must start from a new list, or that nothing was saved.
    fn grants_were_refused(
        &mut self,
        grants: &[(Arc<str>, Grant)],
        code: &Arc<str>,
        detail: &Detail,
    ) {
        let has_changed = &**code == "ability_changed";
        let mut about: Vec<Arc<str>> = grants.iter().map(|(id, _)| id.clone()).collect();
        if &**code == "save_unconfirmed" {
            for id in about {
                self.doubts.insert(Doubt::Ability(id.clone()));
                self.ability_notes.insert(id, AbilityNote::SaveUnconfirmed);
            }
            return;
        }
        if &**code == "ability_changes_required" {
            if let Some(named) = detail.abilities.as_ref().filter(|ids| !ids.is_empty()) {
                about.clone_from(named);
            }
            for id in about {
                // The old draft couldn't show the choice that is saved now. Start again from the next list.
                self.draft.abilities.remove(&id);
                let note = not_saved(Some(code.clone()), detail, true);
                self.ability_notes.insert(id, AbilityNote::NotSaved(note));
            }
            return;
        }
        if about.len() > 1 {
            let is_a_check = matches!(
                &**code,
                "operator_confirmation_declined" | "operator_confirmation_unavailable"
            );
            if is_a_check {
                return self.says(Said::NotVerified);
            }
            let fits = detail.max.filter(|max| (1..about.len()).contains(max));
            if &**code == "invalid_request"
                && detail.field.as_deref() == Some("/items")
                && let Some(most) = fits
            {
                return self.says(Said::AtMost { most });
            }
            self.says(Said::NotSaved);
            about = detail.abilities.clone().unwrap_or_default();
            if !has_changed {
                // They can have been refused for different reasons, and the code is only that of the first.
                about.truncate(1);
            }
        }
        for id in about {
            let note = not_saved(Some(code.clone()), detail, true);
            self.ability_notes
                .insert(id.clone(), AbilityNote::NotSaved(note));
            if has_changed {
                self.choose_anew.insert(id.clone());
                self.reading.choices.remove(&id);
            }
        }
    }

    fn ability_off_ended(&mut self, id: &Arc<str>, became: Became) {
        match became {
            Became::Saved { .. } => {
                self.draft.abilities.remove(id);
                self.set_access(id, Access::Off, None);
                self.reading.choices.remove(id);
                self.choosing.remove(id);
                self.open.remove(id);
            }
            Became::Refused { code, detail } => {
                let note = not_saved(Some(code), &detail, false);
                self.ability_notes
                    .insert(id.clone(), AbilityNote::NotSaved(note));
            }
            Became::NotSent => {
                self.says(Said::NotSaved);
                let note = not_saved(None, &Detail::default(), false);
                self.ability_notes
                    .insert(id.clone(), AbilityNote::NotSaved(note));
            }
            Became::NotKnown => {
                self.says(Said::NotKnown);
                self.doubts.insert(Doubt::Ability(id.clone()));
                self.ability_notes.insert(id.clone(), AbilityNote::NotKnown);
            }
            Became::BeingSetUp
            | Became::StillInDoubt { .. }
            | Became::TurnedOff
            | Became::Pending { .. }
            | Became::Moving
            | Became::Elsewhere => {}
        }
    }

    fn set_access(&mut self, id: &str, access: Access, changes: Option<bool>) {
        let rows = self
            .reading
            .abilities
            .iter_mut()
            .flat_map(|abilities| &mut abilities.rows);
        for row in rows.filter(|row| *row.id == *id) {
            let row = Arc::make_mut(row);
            row.changes = match access {
                Access::On => changes,
                _ => row.changes.map(|_| false),
            };
            row.access = access.clone();
            row.may_still_finish = false;
            row.message = None;
        }
    }

    /// The page has read how things stand after a save, and can be changed again.
    fn save_is_through(&mut self) {
        let Some(saving) = self.saving.take() else {
            return;
        };
        self.only_here.clear();
        for id in self.choose_anew.clone() {
            self.reading.lanes().renew(What::Choices(id));
        }
        // What was in doubt and is there now has left the draft, too. So everything that the person has changed was saved.
        let is_all_there = self.draft.count() == 0 && self.leaving.is_empty();
        if is_all_there && !saving.has_failed && self.place == Place::Here {
            self.said = vec![Said::Saved];
        }
    }
}

fn not_saved(code: Option<Arc<str>>, detail: &Detail, turning_on: bool) -> NotSaved {
    NotSaved {
        code: code.filter(|code| !code.is_empty()),
        reason: detail.reason.clone(),
        token: detail.token.clone(),
        turning_on,
        reasons: detail.reasons.clone(),
    }
}

impl Configuration {
    /// The computer has saved these changes. The next reading says so, too, with everything that follows from them.
    fn takes(&mut self, changes: &BTreeMap<Item, Change>) {
        for (item, change) in changes {
            match (item, change) {
                (Item::Tool(tag), Change::Tool(change)) => {
                    let all = self.tools.iter_mut().chain(&mut self.other_tools);
                    for tool in all.filter(|tool| tool.tag == *tag) {
                        let tool = Arc::make_mut(tool);
                        tool.checked = change.checked.unwrap_or(tool.checked);
                        if let Some(way) = change.way {
                            tool.delivery = way.word().into();
                        }
                        if let Some(service) = &change.served_by {
                            let tools = tool.candidate_tools.get(service);
                            tool.tools = tools.cloned().unwrap_or_default();
                            tool.served_by = Some(service.clone());
                        }
                        if let Some(unticked) = &change.unticked {
                            for single in &mut tool.tools {
                                single.unticked = unticked.contains(&single.name);
                            }
                        }
                    }
                }
                (Item::Flow(package), Change::Flow(on)) => {
                    for flow in self
                        .flows
                        .iter_mut()
                        .filter(|flow| flow.package == *package)
                    {
                        Arc::make_mut(flow).checked = *on;
                    }
                }
                (Item::Skill(id), Change::Skill(wish)) => {
                    let all = self.skills.iter_mut().flat_map(|skills| &mut skills.items);
                    for skill in all.filter(|skill| skill.id == *id) {
                        let skill = Arc::make_mut(skill);
                        skill.chosen = match wish {
                            SkillWish::Default => None,
                            SkillWish::To(one) => Some(*one),
                        };
                        skill.effective = skill.chosen.or(skill.default);
                        skill.reason_code = None;
                        skill.reason = None;
                    }
                }
                _ => {}
            }
        }
    }
}
