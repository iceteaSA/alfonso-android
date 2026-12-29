//! The object that holds everything: the last list of each computer, what the person is about to revoke, and what became of
//! it.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use phone_merge::{ComputerKey, FonsoId, Millis};
use serde::Serialize;

use crate::{
    CLIENT_FEATURES,
    asking::{Asking, Press},
    disk,
    held::{Grant, Held},
    join::{HolderGroup, Side, Stoppers, arrange, names, stoppers},
    json::Unexpected,
    limits,
    list::{Answer, HeldModule, WentBack, follow, read_answer},
    revoke::Target,
    rows::{ComputerName, Module, Said},
    sheet::Given,
    signed::Prepare,
    tap::{OnList, TapState},
    words::folded,
    work::{Counter, Work},
};

/// A paired computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Computer {
    /// What it is.
    pub key: ComputerKey,
    /// What the person calls it.
    pub name: Arc<str>,
    /// Its own id, with which the computers speak about each other. `None` while the phone doesn't know it.
    pub machine: Option<Arc<str>>,
    /// The names of its modules from its catalog, as far as it's read.
    pub modules: Arc<[Module]>,
}

/// A Fonso, as far as this page needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fonso {
    /// Its id.
    pub id: FonsoId,
    /// Its name.
    pub name: Arc<str>,
    /// The computer that it's on. `None` if that isn't known, which doesn't mean that it has moved.
    pub on: Option<ComputerKey>,
}

/// Which reading an answer belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// Which revoke an end belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallId(pub(crate) u64);

/// A call of `permissions.list_all` to be made. Each has to come back in [`Permissions::heard`], once.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "the computer has to be asked"]
pub struct Ask {
    /// For [`Permissions::heard`].
    pub id: AskId,
    /// The computer to ask.
    pub computer: ComputerKey,
    /// The parameters, as JSON.
    pub params: String,
}

/// A call of `permissions.revoke` to be made, once. It takes a permission away, or a refusal. Each has to come back in
/// [`Permissions::ended`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "nothing changes before this is sent"]
pub struct Call {
    /// For [`Permissions::ended`].
    pub id: CallId,
    /// The computer that has to do it.
    pub computer: ComputerKey,
    /// The parameters, as JSON.
    pub params: String,
}

/// Acknowledges exactly the restore notice the person saw. It doesn't change a permission.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "the computer has to hear which notice was seen"]
pub struct SeenWentBack {
    /// The computer that issued the notice.
    pub computer: ComputerKey,
    /// The notice the person saw, not necessarily the newest one on the computer.
    pub noticed_at_ms: Millis,
}

impl SeenWentBack {
    /// What `permissions.went_back_seen` takes.
    pub fn params(&self) -> String {
        serde_json::json!({"noticed_at_ms": self.noticed_at_ms}).to_string()
    }
}

/// How a reading has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The computer has refused it with this code.
    Refused(&'a str),
    /// There was no answer.
    NoAnswer,
}

/// What a reading has changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Taken {
    /// The list is another one, so [`Permissions::to_keep`] has something new for the disk.
    pub list_changed: bool,
    /// Why the answer couldn't be read, for the record. It quotes nothing.
    pub unexpected: Option<Unexpected>,
}

/// Why the last reading of a computer has brought nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Trouble {
    NoAnswer,
    NotAllowed,
}

/// Whose word says which id belongs to a paired computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ids {
    /// The computer's own list, or else its pairing. For the rows.
    OfTheList,
    /// Its pairing alone. **For everything beside a yes that allows something:** the sheet that is signed, and the question "Allow again".
    /// There the name of a computer is what the person decides by. One that somebody has taken over can mark another machine as itself in its
    /// list, and that machine would stand there under its name.
    OfThePairing,
}

/// One paired computer and what is known of it.
#[derive(Debug)]
pub(crate) struct Lane {
    pub computer: Computer,
    pub name: Arc<ComputerName>,
    /// Its own id for the rows. What it says about itself in its list counts more than what the caller knows. **It never goes into a sheet
    /// that is signed:** see [`Ids`].
    pub machine: Option<Arc<str>>,
    /// `None` until there is a list.
    pub modules: Option<Vec<HeldModule>>,
    pub went_back: Option<WentBack>,
    pub can_dismiss_went_back: bool,
    /// The notice hidden while its acknowledgement is out, or until a list asked after its end arrives.
    pub dismissing_went_back: Option<(Millis, Option<u64>)>,
    /// The shared permissions in it that count, so that nobody has to look through all rows for one.
    pub grants: HashSet<Grant>,
    version: Option<Arc<str>>,
    pub checked_at: Option<Millis>,
    /// It has answered since the app was started.
    pub is_read: bool,
    pub trouble: Option<Trouble>,
    /// The newest reading that has ended.
    pub heard: u64,
    /// Which of the computers has answered last has the highest number here.
    pub answered: u64,
    /// The readings under way, each with the version that it named.
    open: Vec<(AskId, Option<Arc<str>>)>,
    /// A list counts as the one after a revoke only if it was asked for later than this. Until then no version is named: it
    /// can be the one from before the revoke, although what counts is another thing.
    whole_after: Option<u64>,
}

/// What a tap is about: a row on one computer.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct CopyKey {
    pub computer: ComputerKey,
    pub module: Arc<str>,
    pub id: Arc<str>,
}

/// What became of a removal.
#[derive(Clone, Debug)]
pub(crate) struct Tap {
    pub call: CallId,
    pub target: Target,
    pub state: TapState,
    /// Only a list that was asked for later than this knows of the end.
    pub after: u64,
    /// The person has pressed on another page, which has [named](Permissions::press_id) the row.
    pub is_named: bool,
}

impl Tap {
    /// Whether it asks once more for a removal that was already done on this computer.
    fn is_repeat(&self) -> bool {
        self.target.row.is_repeatable()
    }

    /// Whether the person can try it again.
    pub(crate) fn is_free(&self) -> bool {
        matches!(
            self.state,
            TapState::NotKnown | TapState::NotReached | TapState::NotRevoked(_)
        )
    }
}

/// What the Fonsos, programs and automations of a person may do without asking, on all their computers.
///
/// There's one for the whole life of the app. See the [crate](crate) for how it's used.
#[derive(Debug, Default)]
pub struct Permissions {
    pub(crate) language: phone_causes::Language,
    pub(crate) lanes: Vec<Lane>,
    pub(crate) fonsos: Vec<Fonso>,
    /// The rows in their order. It's made anew after each change of a list or a name.
    pub(crate) holders: Vec<HolderGroup>,
    /// Where the refusals are that keep something in `holders` from counting. It's made together with it.
    pub(crate) stoppers: Stoppers,
    pub(crate) taps: HashMap<CopyKey, Tap>,
    pub(crate) press: Option<Press>,
    /// What a computer has to prepare for the press, until somebody has taken it.
    pub(crate) prepare: Option<Prepare>,
    /// What the person has signed, the newest last.
    pub(crate) given: Vec<Given>,
    /// How many readings have ended.
    answers: u64,
    /// The last number that was given before the page was closed.
    pub(crate) closed_at: u64,
    pub(crate) said: Vec<Said>,
    /// The last number that was given to a reading, a call or a sentence.
    pub(crate) number: u64,
    pub(crate) work: Counter,
}

#[derive(Serialize)]
struct Params<'a> {
    #[serde(rename = "clientFeatures")]
    client_features: &'a [&'a str],
    #[serde(skip_serializing_if = "Option::is_none")]
    since_version: Option<&'a str>,
}

impl Permissions {
    /// What language a page asked for next will read its rows in.
    pub fn set_language(&mut self, language: phone_causes::Language) -> bool {
        std::mem::replace(&mut self.language, language) != language
    }
    /// One without computers.
    pub fn new() -> Self {
        Self::default()
    }

    /// The paired computers, in the order of pairing. One that is gone takes everything with it that it said.
    ///
    /// To be called at the start, before [`restore`](Self::restore), and whenever a computer, a name or a catalog changes.
    pub fn set_computers(&mut self, computers: Vec<Computer>) {
        let now = self.lanes.iter().map(|lane| &lane.computer);
        if now.eq(&computers) {
            return;
        }
        let names = names(computers.iter().map(|one| (&one.key, &one.name)));
        let mut old = std::mem::take(&mut self.lanes);
        for (computer, name) in computers.into_iter().zip(names) {
            let known = old
                .iter()
                .position(|lane| lane.computer.key == computer.key);
            let mut lane = known.map_or_else(|| Lane::new(&computer, &name), |at| old.remove(at));
            lane.computer = computer;
            lane.name = name;
            self.lanes.push(lane);
        }
        let lanes = &self.lanes;
        let is_paired = |key: &ComputerKey| lanes.iter().any(|lane| lane.computer.key == *key);
        self.taps.retain(|copy, _| is_paired(&copy.computer));
        self.given.retain(|one| is_paired(one.computer()));
        self.said.retain(|said| is_paired(&said.computer.key));
        self.arrange();
        self.look_at_press();
    }

    /// The Fonsos with their names, and where each is. In any order.
    pub fn set_fonsos(&mut self, fonsos: Vec<Fonso>) {
        if self.fonsos != fonsos {
            self.fonsos = fonsos;
            self.arrange();
            self.look_at_press();
        }
    }

    /// Takes the list from the disk that [`to_keep`](Self::to_keep) has made for this computer. It's shown until the
    /// computer answers. Bytes that this version can't read are as good as none, and so is a list for a computer that has
    /// one already. Returns whether there is one now.
    pub fn restore(&mut self, computer: &ComputerKey, bytes: &[u8]) -> bool {
        let lane = (self.lanes.iter_mut()).find(|lane| lane.computer.key == *computer);
        let Some(lane) = lane.filter(|lane| lane.modules.is_none()) else {
            return false;
        };
        let Some(kept) = disk::read(bytes) else {
            return false;
        };
        lane.modules = Some(kept.modules);
        lane.version = kept.version;
        lane.went_back = kept.went_back;
        lane.checked_at = Some(kept.checked_at);
        self.arrange();
        true
    }

    /// What to write to the disk for the next start, for this computer. It replaces what was written before. `None` if there
    /// is nothing yet.
    ///
    /// Rows that may have a mail address in them aren't in it, only their number.
    pub fn to_keep(&self, computer: &ComputerKey) -> Option<Vec<u8>> {
        let lane = self.lane(computer)?;
        let modules = lane.modules.as_ref()?;
        Some(disk::write(
            lane.checked_at?,
            lane.version.as_ref(),
            modules,
            lane.went_back,
        ))
    }

    /// Changes only what the phone offers, not what the computer said about its permissions.
    pub fn can_dismiss_went_back(&mut self, computers: &[ComputerKey]) -> bool {
        let mut changed = false;
        for lane in &mut self.lanes {
            let can = computers.contains(&lane.computer.key);
            changed |= lane.can_dismiss_went_back != can && lane.went_back.is_some();
            lane.can_dismiss_went_back = can;
        }
        changed
    }

    /// Hides the card immediately, without changing the saved list. A stale card cannot dismiss a newer notice.
    pub fn dismiss_went_back(
        &mut self,
        computer: &ComputerKey,
        noticed_at_ms: Millis,
    ) -> Option<SeenWentBack> {
        let lane = self
            .lanes
            .iter_mut()
            .find(|lane| lane.computer.key == *computer)?;
        if !lane.can_dismiss_went_back || lane.visible_went_back()?.noticed_at_ms != noticed_at_ms {
            return None;
        }
        lane.dismissing_went_back = Some((noticed_at_ms, None));
        Some(SeenWentBack {
            computer: computer.clone(),
            noticed_at_ms,
        })
    }

    /// Only a new list can settle a dismissal. If we don't know whether it arrived, leave the notice visible meanwhile.
    pub fn went_back_seen_ended(&mut self, seen: &SeenWentBack, answered: bool) -> Option<Ask> {
        let lane = self
            .lanes
            .iter_mut()
            .find(|lane| lane.computer.key == seen.computer)?;
        if lane.dismissing_went_back == Some((seen.noticed_at_ms, None)) {
            lane.dismissing_went_back = answered.then_some((seen.noticed_at_ms, Some(self.number)));
        }
        self.ask(&seen.computer)
    }

    /// The next reading of this computer. `None` if it isn't paired.
    ///
    /// It's to be made when the page opens, when the app comes to the front with it, when the computer has a new session,
    /// after a yes on an approval while the page is there, and every 30 seconds while it's shown.
    pub fn ask(&mut self, computer: &ComputerKey) -> Option<Ask> {
        let number = self.next_number();
        let lane = (self.lanes.iter_mut()).find(|lane| lane.computer.key == *computer)?;
        let version = match lane.whole_after {
            None if lane.modules.is_some() => lane.version.clone(),
            _ => None,
        };
        let params = Params {
            client_features: &CLIENT_FEATURES,
            since_version: version.as_deref(),
        };
        let params = serde_json::to_string(&params).expect("texts can always be written");
        if lane.open.len() == limits::OPEN_ASKS {
            lane.open.remove(0);
        }
        lane.open.push((AskId(number), version));
        Some(Ask {
            id: AskId(number),
            computer: computer.clone(),
            params,
        })
    }

    /// How a reading has ended. `now` is the time of day, in Unix milliseconds.
    pub fn heard(&mut self, id: AskId, came: Came<'_>, now: Millis) -> Taken {
        let mut taken = Taken::default();
        let is_asked = |lane: &Lane| lane.open.iter().any(|(open, _)| *open == id);
        let Some(index) = self.lanes.iter().position(is_asked) else {
            return taken;
        };
        let lane = &mut self.lanes[index];
        let at = lane.open.iter().position(|(open, _)| *open == id);
        let (_, asked_version) = lane.open.remove(at.expect("it was found"));
        if id.0 < lane.heard {
            // Something newer is known already.
            return taken;
        }
        lane.heard = id.0;
        if lane
            .dismissing_went_back
            .is_some_and(|(_, after)| after.is_some_and(|after| id.0 > after))
        {
            lane.dismissing_went_back = None;
        }
        let computer = lane.computer.key.clone();
        self.answers += 1;
        lane.answered = self.answers;
        let answer = match came {
            Came::Answer(body) => read_answer(body).and_then(|answer| match answer {
                // It says something only about the list that is still here.
                Answer::Unchanged { version }
                    if asked_version.is_none()
                        || lane.version != asked_version
                        || version.is_some() && version != asked_version =>
                {
                    lane.version = None;
                    Err(Unexpected::new(
                        "unchanged, and nobody asked about that version",
                    ))
                }
                answer => Ok(answer),
            }),
            Came::Refused("permissions_operator_required") => {
                lane.trouble = Some(Trouble::NotAllowed);
                self.look_at_press();
                return taken;
            }
            Came::Refused(_) | Came::NoAnswer => {
                lane.trouble = Some(Trouble::NoAnswer);
                self.look_at_press();
                return taken;
            }
        };
        match answer {
            Err(unexpected) => {
                // Whatever it was, it wasn't a list. The last one is as old as if nothing had come.
                lane.trouble = Some(Trouble::NoAnswer);
                taken.unexpected = Some(unexpected);
            }
            Ok(Answer::Unchanged { .. }) => {
                lane.has_answered(now);
                self.settle(index, id);
                self.settle_what_was_given(&computer, id.0);
            }
            Ok(Answer::Whole {
                version,
                modules,
                went_back,
            }) => {
                let old = lane.modules.take();
                let before = old.clone();
                let modules = follow(old.unwrap_or_default(), lane.checked_at, modules);
                taken.list_changed = before.as_ref() != Some(&modules)
                    || lane.version != version
                    || lane.went_back != went_back;
                let is_other = before.as_ref() != Some(&modules);
                lane.modules = Some(modules);
                lane.version = version;
                lane.went_back = went_back;
                if lane.whole_after.is_some_and(|after| id.0 > after) {
                    lane.whole_after = None;
                }
                lane.has_answered(now);
                self.settle(index, id);
                if is_other {
                    self.arrange();
                }
                self.settle_what_was_given(&computer, id.0);
            }
        }
        self.look_at_press();
        taken
    }

    /// Lets a list of a computer decide what became of the revokes there.
    fn settle(&mut self, index: usize, asked: AskId) {
        let lane = &self.lanes[index];
        self.taps.retain(|copy, tap| {
            if copy.computer != lane.computer.key {
                return true;
            }
            let on_list = match lane.find(&copy.module, &copy.id) {
                None => OnList::Gone,
                Some((_, true)) => OnList::NotRead,
                // Such a row looks the same before and after another request, so only a later list knows of that one.
                Some((row, _))
                    if row.kept.is_some() && !(row.is_repeatable() && tap.is_repeat()) =>
                {
                    OnList::SaysItself
                }
                Some((row, _)) if row.grant() != tap.target.row.grant() => OnList::Another,
                Some((row, _)) if row.pending.is_some() => OnList::Waits,
                Some(_) => OnList::Allowed,
            };
            tap.state.outlives(on_list, asked.0 > tap.after)
        });
    }

    /// Makes the rows anew.
    fn arrange(&mut self) {
        for lane in &mut self.lanes {
            lane.machine = lane.own_machine();
            let modules = lane.modules.iter().flatten();
            lane.grants = modules.flat_map(HeldModule::grants).cloned().collect();
        }
        let sides: Vec<Side<'_>> = self.lanes.iter().map(Lane::side).collect();
        let mut holders = arrange(&sides, &self.fonsos, &self.work);
        for holder in &mut holders {
            let stopped = holder.groups.iter().filter(|group| !self.counts(group));
            holder.row.count -= u32::try_from(stopped.count()).unwrap_or(u32::MAX);
        }
        self.stoppers = stoppers(&holders, &self.work);
        self.holders = holders;
    }

    pub(crate) fn lane(&self, computer: &ComputerKey) -> Option<&Lane> {
        self.lanes
            .iter()
            .find(|lane| lane.computer.key == *computer)
    }

    pub(crate) fn next_number(&mut self) -> u64 {
        self.number += 1;
        self.number
    }

    /// From now on only a list that is asked for later says how it stands on this computer.
    pub(crate) fn read_whole(&mut self, computer: &ComputerKey) -> Option<Ask> {
        self.needs_whole(computer);
        self.ask(computer)
    }

    pub(crate) fn needs_whole(&mut self, computer: &ComputerKey) {
        let after = self.number;
        let mut lanes = self.lanes.iter_mut();
        if let Some(lane) = lanes.find(|lane| lane.computer.key == *computer) {
            lane.whole_after = Some(after);
        }
    }

    /// Where the question before a removal stands, or `None` if nothing is asked.
    pub fn asking(&self) -> Option<&Asking> {
        self.press.as_ref().map(|press| &press.asking)
    }

    /// The person has put a sentence of a module away.
    pub fn put_away(&mut self, said: u64) {
        self.said.retain(|one| one.id != said);
    }

    /// The page is closed. What only its reader had to know goes with it: why something wasn't revoked, what a module said
    /// about a revoke, and a question without an answer. What was sent stays until its end.
    pub fn close(&mut self) {
        self.close_over_the_rules();
        self.closes_what_was_given();
    }

    /// The same while another page still shows the [`service_rules`](Self::service_rules). For that one, signed records stay that a
    /// computer has taken and hasn't told the others yet. Without them it would offer the same removal again.
    pub fn close_over_the_rules(&mut self) {
        self.said.clear();
        self.press = None;
        self.prepare = None;
        self.closed_at = self.number;
        self.taps
            .retain(|_, tap| !matches!(tap.state, TapState::NotReached | TapState::NotRevoked(_)));
    }

    #[doc(hidden)]
    pub fn work(&self) -> Work {
        self.work.total()
    }
}

impl Lane {
    fn new(computer: &Computer, name: &Arc<ComputerName>) -> Self {
        Self {
            computer: computer.clone(),
            name: name.clone(),
            machine: None,
            modules: None,
            went_back: None,
            can_dismiss_went_back: false,
            dismissing_went_back: None,
            grants: HashSet::new(),
            version: None,
            checked_at: None,
            is_read: false,
            trouble: None,
            heard: 0,
            answered: 0,
            open: Vec::new(),
            whole_after: None,
        }
    }

    fn has_answered(&mut self, now: Millis) {
        self.checked_at = Some(now);
        self.is_read = true;
        self.trouble = None;
    }

    pub(crate) fn visible_went_back(&self) -> Option<WentBack> {
        self.went_back.filter(|notice| {
            self.dismissing_went_back
                .is_none_or(|(hidden, _)| hidden != notice.noticed_at_ms)
        })
    }

    pub(crate) fn module(&self, id: &str) -> Option<&HeldModule> {
        self.modules
            .iter()
            .flatten()
            .find(|module| *module.id == *id)
    }

    /// The row with this id, and whether the newest list doesn't have it.
    pub(crate) fn find(&self, module: &str, id: &str) -> Option<(&Arc<Held>, bool)> {
        let (row, carried) = self.module(module)?.find(id)?;
        Some((row, carried.is_some()))
    }

    /// The name of a module for the person.
    pub(crate) fn module_name(&self, id: &Arc<str>) -> Arc<Module> {
        let known = self.computer.modules.iter().find(|module| module.id == *id);
        Arc::new(known.cloned().unwrap_or_else(|| Module {
            id: id.clone(),
            name: id.clone(),
        }))
    }

    /// Its own id by this word.
    pub(crate) fn machine_by(&self, ids: Ids) -> Option<&Arc<str>> {
        match ids {
            Ids::OfTheList => self.machine.as_ref(),
            Ids::OfThePairing => self.computer.machine.as_ref(),
        }
    }

    fn own_machine(&self) -> Option<Arc<str>> {
        let rows = self
            .modules
            .iter()
            .flatten()
            .flat_map(|module| &module.rows);
        let told = rows.filter_map(|row| {
            let computers = &row.shared.as_ref()?.computers;
            computers.iter().find(|one| one.itself)
        });
        (told.map(|one| one.machine.clone()).next()).or_else(|| self.computer.machine.clone())
    }

    fn side(&self) -> Side<'_> {
        let mut modules = Vec::new();
        for held in self.modules.iter().flatten() {
            let module = self.module_name(&held.id);
            let search = folded(&module.name).into();
            modules.push((held, module, search));
        }
        Side {
            name: &self.name,
            modules,
        }
    }
}
