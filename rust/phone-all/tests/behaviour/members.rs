//! Rooms and who is in them, in the toy world.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::Arc;

use phone_all::{Members, MembersPage};
use phone_changes::{Member, Tap};
use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    BoardTrouble, Call, Change, ComputerKey, Event, Facts, Feature, FonsoId, Millis, Now, OpenRoom,
    Order, Owed, PendingChange, Random, RoomId, RoomMember, RoomPending, Rsvp, TapEnd,
};
use phone_members::{
    Act, Deed, Did, Draft, How, Joins, Look, NotMade, Open, Page, Refusal, RepairEnd, RoomPage,
};
use phone_rooms::{Fault, MakingState, RoomKind, RoomState};
use serde_json::{Value, json};

use crate::by_hand::{
    PAGE, Phone, TOO_OLD, computer, facts, fonso, later, refused_with_a_reason, words,
};

/// The core reads the open room again after this time.
const READS_AFTER: Millis = 2_000;

/// A room as its computer has it.
#[derive(Clone, Debug)]
struct Theirs {
    computer: ComputerKey,
    kind: RoomKind,
    state: RoomState,
    fault: Option<Fault>,
    /// Each with whether it's there.
    members: BTreeMap<FonsoId, bool>,
    chair: Option<FonsoId>,
    you_are_there: bool,
    pending: Vec<RoomPending>,
    /// What the hub says to at this moment, and whether it's a yes.
    at_the_hub: Vec<(Millis, bool, FromHub)>,
}

#[derive(Clone, Debug)]
enum FromHub {
    Invites(FonsoId, Arc<str>),
    Removes(FonsoId),
    Leaves(Arc<str>),
    Ends,
    Copied,
}

/// How often something has happened in all lives together. A world in which something never happens proves nothing about it.
type Reached = Rc<RefCell<BTreeMap<String, usize>>>;

struct Computers {
    rooms: BTreeMap<RoomId, Theirs>,
    /// The page that was opened last.
    opened: Option<Open>,
    /// The open room as it was read last, and when.
    read: Option<Arc<OpenRoom>>,
    read_at: Millis,
    mark: Cell<u64>,
    now: Millis,
    /// Counts the taps, so that they end in different ways.
    taps: usize,
    /// Everybody who has ever come into a room or gone from it since the page of it was opened, by the room's own doing.
    was_so: BTreeSet<(RoomId, String)>,
    /// How often each room was repaired.
    repairs: usize,
    reached: Reached,
}

fn key(number: usize) -> ComputerKey {
    format!("{number:064x}").into()
}

fn id_of(at: usize) -> FonsoId {
    format!("fonso-{at}").into()
}

fn body(value: &Value) -> Said {
    Said::Body(value.to_string().into())
}

fn receipt(room: &RoomId, state: &str, event: &str) -> Said {
    body(&json!({"roomId": room.as_str(), "eventId": event, "state": state}))
}

fn rejected(room: &RoomId, reason: &str) -> Said {
    body(&json!({
        "result": {"roomId": room.as_str(), "eventId": "ev", "state": "rejected", "reason": reason},
    }))
}

impl Theirs {
    fn new(dice: &mut Dice) -> Self {
        let members = (0..4)
            .filter(|_| dice.once_in(2))
            .map(|at| (id_of(at), true));
        let members: BTreeMap<FonsoId, bool> = members.collect();
        let is_channel = !dice.once_in(4);
        Self {
            computer: key(dice.below(3) + 1),
            kind: match is_channel {
                true => RoomKind::Channel,
                false => RoomKind::Meeting,
            },
            state: match (is_channel, dice.below(4)) {
                (false, 0) => RoomState::Convened,
                (_, 1) => RoomState::Adjourned,
                _ => RoomState::Active,
            },
            fault: dice.once_in(3).then_some(Fault::Gapped),
            chair: members.keys().next().filter(|_| dice.once_in(2)).cloned(),
            members,
            you_are_there: !dice.once_in(4),
            pending: Vec::new(),
            at_the_hub: Vec::new(),
        }
    }

    fn as_read(&self, room: &RoomId, looked: u64) -> OpenRoom {
        let members = self.members.iter().map(|(fonso, is_present)| RoomMember {
            harness: "h".into(),
            session: fonso.as_str().into(),
            fonso: Some(fonso.clone()),
            name: Some(fonso.as_str().into()),
            is_chair: self.chair.as_ref() == Some(fonso),
            rsvp: Rsvp::Accepted,
            is_present: *is_present,
            is_you: false,
        });
        let you = RoomMember {
            harness: "ck-operator".into(),
            session: "operator".into(),
            fonso: None,
            name: Some("Robin".into()),
            is_chair: false,
            rsvp: Rsvp::Accepted,
            is_present: self.you_are_there,
            is_you: true,
        };
        OpenRoom {
            room: room.clone(),
            computer: self.computer.clone(),
            title: Some("Release planning".into()),
            kind: self.kind,
            state: self.state,
            fault: self.fault,
            members: Some(members.chain([you]).collect()),
            pending: self.pending.clone().into(),
            may_leave: self.you_are_there && !self.state.has_ended(),
            looked,
        }
    }

    /// What is so now, in the words of a note.
    fn is_so(&self) -> impl Iterator<Item = String> {
        let is_in = (0..4).map(id_of).map(|fonso| {
            let is_in = self.members.contains_key(&fonso);
            format!("{fonso:?} is in it: {is_in}")
        });
        let you = format!("you are there: {}", self.you_are_there);
        let over = format!("it has ended: {}", self.state.has_ended());
        is_in.chain([you, over])
    }
}

impl Computers {
    fn new(dice: &mut Dice, reached: &Reached) -> Self {
        let rooms = (0..3).map(|at| (format!("rm-{at}").into(), Theirs::new(dice)));
        Self {
            rooms: rooms.collect(),
            opened: None,
            read: None,
            read_at: 0,
            mark: Cell::new(0),
            now: 0,
            taps: 0,
            was_so: BTreeSet::new(),
            repairs: 0,
            reached: reached.clone(),
        }
    }

    fn reaches(&self, what: impl Into<String>) {
        *self.reached.borrow_mut().entry(what.into()).or_default() += 1;
    }

    fn open(&self) -> Option<&RoomId> {
        match &self.opened {
            Some(Open::Room(room)) => Some(room),
            _ => None,
        }
    }

    fn reads(&mut self) {
        self.read_at = self.now;
        let mark = self.mark.get();
        let room = self.open().cloned();
        self.read = room.map(|room| Arc::new(self.rooms[&room].as_read(&room, mark)));
    }

    /// What has happened in the rooms is remembered, because a note may say it for a while after it isn't so any more.
    fn notes_what_is_so(&mut self) {
        for (room, theirs) in &self.rooms {
            self.was_so
                .extend(theirs.is_so().map(|what| (room.clone(), what)));
        }
    }

    /// The hub says yes or no.
    fn hub_says(&mut self) {
        for theirs in self.rooms.values_mut() {
            let now = self.now;
            let (due, waits): (Vec<_>, Vec<_>) =
                theirs.at_the_hub.drain(..).partition(|(at, ..)| *at <= now);
            theirs.at_the_hub = waits;
            for (_, is_yes, what) in due {
                let (event, change): (Option<Arc<str>>, _) = match what {
                    FromHub::Invites(fonso, event) => {
                        if is_yes {
                            theirs.members.insert(fonso.clone(), true);
                        }
                        let name = None;
                        let fonso = Some(fonso);
                        (Some(event), Some(PendingChange::Invite { fonso, name }))
                    }
                    FromHub::Removes(fonso) => {
                        if is_yes {
                            theirs.members.remove(&fonso);
                        }
                        (None, None)
                    }
                    FromHub::Leaves(event) => {
                        theirs.you_are_there &= !is_yes;
                        (Some(event), Some(PendingChange::Leave))
                    }
                    FromHub::Ends => {
                        if is_yes {
                            theirs.state = RoomState::Adjourned;
                        }
                        (None, None)
                    }
                    FromHub::Copied => {
                        theirs.fault = None;
                        (None, None)
                    }
                };
                theirs.pending.retain(|its| its.event != event);
                if let Some(what) = change.filter(|_| !is_yes) {
                    let reason = Some("terminal".into());
                    theirs.pending.push(RoomPending {
                        send_id: event.clone(),
                        event,
                        what,
                        state: MakingState::Refused { reason },
                    });
                }
            }
        }
        self.notes_what_is_so();
    }
}

fn named(member: &Member) -> FonsoId {
    match member {
        Member::Id(id) => id.as_str().into(),
        Member::Name(name) => panic!("a name can mean two: {name}"),
    }
}

impl Toy for Computers {
    type Feature = Members;

    fn begins(&self, random: Random) -> Members {
        // The marks of a new core begin anew, and with them those of the room.
        self.mark.set(0);
        Members::new(random)
    }

    fn opens(&mut self, _: &Facts, dice: &mut Dice) -> Option<Open> {
        let open = match dice.below(4) {
            0 => Open::NewRoom(Draft::default()),
            _ => {
                let rooms: Vec<&RoomId> = self.rooms.keys().collect();
                Open::Room((*dice.one_of(&rooms)?).clone())
            }
        };
        self.opened = Some(open.clone());
        self.reads();
        Some(open)
    }

    fn does(&mut self, page: &MembersPage, dice: &mut Dice) -> Option<Did> {
        match &*page.its {
            Page::NewRoom(page) => Some(match dice.below(6) {
                0 => Did::Title("界".repeat(dice.below(200)).as_str().into()),
                1 => Did::Joins(Joins::Open),
                2 => Did::Choose(dice.one_of(&page.fonsos)?.fonso.clone()),
                3 => Did::On(dice.one_of(&page.computers)?.key.clone()),
                4 => Did::Search(["", "1", "nobody"][dice.below(3)].into()),
                _ => Did::Create,
            }),
            Page::Made(_) => None,
            Page::Room(page) => {
                if let Some(its) = dice.one_of(&page.refused)
                    && let Some(send_id) = &its.send_id
                    && dice.once_in(3)
                {
                    return Some(Did::Dismiss(send_id.clone()));
                }
                Some(match dice.below(10) {
                    0 => Did::Leave,
                    1 => Did::End,
                    2 | 3 => Did::Repair,
                    4 | 5 => {
                        let members = page.members.as_ref()?;
                        let its = members.iter().filter_map(|row| row.fonso.clone());
                        Did::Remove(dice.one_of(&its.collect::<Vec<_>>())?.clone())
                    }
                    _ => match (page.look, dice.one_of(&page.candidates)) {
                        (Look::Invite, Some(its)) => Did::Invite(its.fonso.clone()),
                        (Look::Invite, None) => Did::Look(Look::Members),
                        _ => Did::Look(Look::Invite),
                    },
                })
            }
        }
    }

    fn answers(&mut self, _: &ComputerKey, call: &Call) -> Said {
        panic!("it asks nothing, and here comes {call:?}");
    }

    fn frame(&mut self, _: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        None
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        assert_eq!(call.operation, "rooms.repair");
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let room: RoomId = params["roomId"].as_str().expect("a room").into();
        self.repairs += 1;
        let (repairs, now) = (self.repairs, self.now);
        let theirs = self.rooms.get_mut(&room).expect("there is such a room");
        assert_eq!(theirs.computer, *computer);
        if theirs.fault.is_none() {
            return Said::Refused("room_not_damaged");
        }
        let copies = |its: &(Millis, bool, FromHub)| matches!(its.2, FromHub::Copied);
        if theirs.at_the_hub.iter().any(copies) {
            return Said::Refused("room_repair_in_progress");
        }
        let outcome = match repairs % 2 {
            0 => {
                theirs.fault = None;
                "kept_local"
            }
            _ => {
                let done = (now + 20_000, true, FromHub::Copied);
                theirs.at_the_hub.push(done);
                "rebuilding_copy"
            }
        };
        body(&json!({"outcome": outcome, "roomId": room.as_str()}))
    }

    fn changes_what_is_known(&mut self, computer: &ComputerKey, tap: &Tap) -> Said {
        self.taps += 1;
        let (number, now) = (self.taps, self.now);
        let event: Arc<str> = format!("ev-{number}").into();
        // The hub says yes at once, a little later, or no.
        let hub = match number % 5 {
            0 | 1 => Some((now + 5_000 * (number as Millis % 4), number % 2 == 0)),
            _ => None,
        };
        let room = match tap {
            Tap::CreateRoom(new) => {
                let length = new.title.as_str().chars().count();
                assert!((1..=120).contains(&length), "{length} characters");
                let new = format!("rm-new-{number}").into();
                return match number % 4 {
                    0 => Said::RefusedWith {
                        code: "invalid_state",
                        detail: Some(br#"{"retry_after_ms":4000}"#.to_vec()),
                        message: None,
                    },
                    1 => Said::Refused("agent_unknown"),
                    2 => receipt(&new, "sending", &event),
                    _ => receipt(&new, "committed", &event),
                };
            }
            Tap::Invite(its) => &its.room,
            Tap::Remove(its) => &its.room,
            Tap::Leave(its) => &its.room,
            Tap::EndRoom(its) => &its.room,
            other => panic!("nobody taps {other:?}"),
        };
        let room: RoomId = room.as_str().into();
        let theirs = self.rooms.get_mut(&room).expect("there is such a room");
        assert_eq!(theirs.computer, *computer);
        if theirs.state.has_ended() {
            return match number % 2 {
                0 => Said::Refused("terminal"),
                _ => rejected(&room, "terminal"),
            };
        }
        let mut lists = |what| {
            theirs.pending.push(RoomPending {
                event: Some(event.clone()),
                send_id: Some(event.clone()),
                what,
                state: MakingState::OnItsWay { waits_for: None },
            });
        };
        let at_the_hub = match tap {
            Tap::Invite(its) => {
                let fonso = named(&its.member);
                if theirs.members.contains_key(&fonso) {
                    return Said::Refused("already_exists");
                }
                if hub.is_some() {
                    lists(PendingChange::Invite {
                        fonso: Some(fonso.clone()),
                        name: None,
                    });
                }
                FromHub::Invites(fonso, event.clone())
            }
            Tap::Remove(its) => {
                let fonso = named(&its.member);
                // It can have become the chair since the room was read.
                if theirs.chair.as_ref() == Some(&fonso) {
                    return Said::Refused("forbidden");
                }
                if !theirs.members.contains_key(&fonso) {
                    return Said::Refused("unknown_member");
                }
                FromHub::Removes(fonso)
            }
            Tap::Leave(_) => {
                if !theirs.you_are_there {
                    return rejected(&room, "unknown_member");
                }
                if hub.is_some() {
                    lists(PendingChange::Leave);
                }
                FromHub::Leaves(event.clone())
            }
            _ => FromHub::Ends,
        };
        let (at, is_yes) = hub.unwrap_or((now, true));
        theirs.at_the_hub.push((at, is_yes, at_the_hub));
        if hub.is_some() {
            return receipt(&room, "sending", &event);
        }
        self.hub_says();
        receipt(&room, "committed", &event)
    }

    fn open_room(&self) -> Option<Arc<OpenRoom>> {
        let read = self.read.clone()?;
        // After a start of the app nobody has asked the room for anything.
        let is_old = read.looked > self.mark.get();
        Some(match is_old {
            true => Arc::new(OpenRoom {
                looked: 0,
                ..OpenRoom::clone(&read)
            }),
            false => read,
        })
    }

    fn reads_the_room(&mut self, room: &RoomId, mark: u64) {
        if self.open() == Some(room) {
            self.mark.set(self.mark.get().max(mark));
            // The answer takes a while.
            self.read_at = self.now - READS_AFTER / 2;
        }
    }

    fn hears_of(&mut self, computer: &ComputerKey, owed: &Owed) -> Said {
        let Owed::PostSettled { room, post } = owed else {
            panic!("it owes {owed:?}");
        };
        let theirs = self.rooms.get_mut(&room.as_str().into()).expect("a room");
        assert_eq!(theirs.computer, *computer);
        theirs.pending.retain(|its| {
            let is_it = its.send_id.as_deref() == Some(post);
            assert!(!is_it || matches!(its.state, MakingState::Refused { .. }));
            !is_it
        });
        self.reaches("a refusal is put away");
        Said::Body(b"{}".to_vec())
    }

    fn is_now(&mut self, now: Now) {
        self.now = now.steady;
        self.hub_says();
        if self.now - self.read_at >= READS_AFTER {
            self.reads();
        }
    }

    fn moves(&mut self, dice: &mut Dice) {
        let at = dice.below(self.rooms.len());
        let theirs = self.rooms.values_mut().nth(at).expect("one of them");
        let fonso = id_of(dice.below(4));
        match dice.below(5) {
            0 => {
                theirs.members.entry(fonso).or_insert(true);
            }
            1 if theirs.chair.as_ref() != Some(&fonso) => {
                theirs.members.remove(&fonso);
            }
            2 => {
                theirs.members.entry(fonso).and_modify(|its| *its = !*its);
            }
            3 => theirs.fault = theirs.fault.or(Some(Fault::Collided)),
            _ => {
                let computer = theirs.computer.clone();
                *theirs = Theirs {
                    computer,
                    ..Theirs::new(dice)
                };
            }
        }
        self.notes_what_is_so();
    }

    fn holds(&self, page: Option<&MembersPage>, facts: &Facts) -> Result<(), String> {
        let Some(page) = page else { return Ok(()) };
        let page = match &*page.its {
            Page::NewRoom(page) => {
                if let Some(ended) = &page.ended {
                    self.reaches(format!("{ended:?}").replace(|sign: char| sign.is_numeric(), ""));
                }
                return Ok(());
            }
            Page::Made(_) => return Err("the sheet has made it and stays".to_owned()),
            Page::Room(page) => page,
        };
        self.says_what_the_room_says(page, facts)
    }

    fn is_right(&self, what: &Open, page: &MembersPage, facts: &Facts) -> Result<(), String> {
        let page = match (what, &*page.its) {
            (Open::NewRoom(_), Page::NewRoom(page)) => {
                let is_ready = page.can_create == !facts.computers.is_empty();
                return match is_ready && !page.is_creating {
                    true => Ok(()),
                    false => Err(format!("the sheet never comes to an end: {page:?}")),
                };
            }
            (Open::Room(room), Page::Room(page)) if *room == page.room => page,
            _ => return Err(format!("{what:?} was opened, and {page:?} is shown")),
        };
        let theirs = &self.rooms[&page.room];
        self.is_the_room(page, theirs)?;
        let is_paired = facts.computer_with_key(&theirs.computer).is_some();
        let goes_on = matches!(theirs.state, RoomState::Active | RoomState::Convened);
        if page.may_invite != (is_paired && goes_on) {
            return Err(format!("somebody can be invited: {}", page.may_invite));
        }
        let offered = |may| match may && is_paired {
            true => Act::Offered,
            false => Act::No,
        };
        let expected = (
            offered(theirs.you_are_there && !theirs.state.has_ended()),
            offered(theirs.kind == RoomKind::Channel && theirs.state == RoomState::Active),
            offered(theirs.fault.is_some()),
        );
        let shown = (page.leave, page.end, page.repair.act);
        // By now a copy is finished, or its time is over.
        if shown != expected || page.repair.is_rebuilding {
            return Err(format!("{:?}, and not {expected:?}", (shown, page.repair)));
        }
        if page
            .note
            .as_ref()
            .is_some_and(|its| its.how == How::NotKnown)
            || page.repair.ended == Some(RepairEnd::NotKnown)
        {
            return Err("it's never known".to_owned());
        }
        if !page.inviting.is_empty() {
            return Err(format!("{:?} never comes", page.inviting));
        }
        Ok(())
    }
}

impl Computers {
    /// The page has everybody whom the room names, and nobody else.
    fn is_the_room(&self, page: &RoomPage, theirs: &Theirs) -> Result<(), String> {
        let shown = page.members.iter().flatten();
        let shown: BTreeMap<_, _> = shown
            .filter_map(|row| Some((row.fonso.clone()?, row.is_present)))
            .collect();
        match shown == theirs.members && page.state == theirs.state {
            true => Ok(()),
            false => Err(format!(
                "{theirs:?} is the room, and the page has {shown:?}"
            )),
        }
    }

    fn says_what_the_room_says(&self, page: &RoomPage, facts: &Facts) -> Result<(), String> {
        let here = facts.open_room.as_ref();
        let here = here.filter(|here| here.room == page.room);
        let there: Vec<_> = here
            .iter()
            .flat_map(|here| here.members.iter().flat_map(|members| members.iter()))
            .map(|its| format!("{}\n{}", its.harness, its.session))
            .collect();
        let shown = page.members.iter().flatten();
        let mut shown: Vec<_> = shown.map(|row| row.key.to_string()).collect();
        shown.sort();
        let mut sorted = there;
        sorted.sort();
        if shown != sorted {
            return Err(format!("{sorted:?} are in it, and the page has {shown:?}"));
        }
        if page.repair.is_rebuilding {
            self.reaches("rebuilding");
        }
        if let Some(end) = page.repair.ended {
            self.reaches(format!("repair {end:?}"));
        }
        if !page.inviting.is_empty() {
            self.reaches("inviting");
        }
        let Some(note) = &page.note else {
            return Ok(());
        };
        self.reaches(format!("{:?} {:?}", note.deed, note.how));
        // A note never says something that wasn't so in the room at some time.
        let fonso = note.whom.as_ref().and_then(|whom| whom.fonso.clone());
        let is_in = |is_in: bool| fonso.map(|fonso| format!("{fonso:?} is in it: {is_in}"));
        let said = match (note.deed, note.how) {
            (Deed::Invite, How::Done | How::Already) => is_in(true),
            (Deed::Remove, How::Done | How::Already) => is_in(false),
            (Deed::Leave, How::Done) => Some("you are there: false".to_owned()),
            (Deed::End, How::Done | How::Already) => Some("it has ended: true".to_owned()),
            _ => None,
        };
        match said {
            Some(said) if !self.was_so.contains(&(page.room.clone(), said.clone())) => {
                Err(format!("the page says that {said}"))
            }
            _ => Ok(()),
        }
    }
}

#[test]
fn members_keep_every_promise() {
    let reached = Reached::default();
    run(|dice| Computers::new(dice, &reached), 0..1_000);
    let reached = reached.borrow();
    let expected = [
        "Invite Done",
        "Invite Refused(HasEnded)",
        "Invite NotKnown",
        "Remove Done",
        "Remove NotKnown",
        "Leave Done",
        "Leave Refused(NotSent)",
        "End Done",
        "End NotKnown",
        "Refused { why: NotReady, whom: None }",
        "NotKnown",
        "repair KeptLocal",
        "repair NotKnown",
        "rebuilding",
        "inviting",
        "a refusal is put away",
    ];
    let never: Vec<_> = (expected.iter())
        .filter(|its| !reached.contains_key(**its))
        .collect();
    assert!(never.is_empty(), "never seen: {never:?} in {reached:?}");
}

// What the toy world has no word for: the end of the sheet, and what the core is told.

fn studio(room: Option<OpenRoom>) -> Facts {
    let its = computer(1, "studio", Some(5));
    Facts {
        fonsos: Arc::new([fonso("fonso-0", "Moss", Some(its.id))]),
        open_room: room.map(Arc::new),
        ..facts(&[its])
    }
}

#[test]
fn the_sheet_ends_with_the_room_that_was_made() {
    let mut phone = Phone::new(Members::new(Random::system()), studio(None));
    phone.hears(Event::Opened(PAGE, Open::NewRoom(Draft::default())));
    phone.hears(Event::Input(PAGE, Did::Title("Release planning".into())));
    let orders = phone.hears(Event::Input(PAGE, Did::Create));
    let [Order::Tap(tap)] = &orders[..] else {
        panic!("{orders:?}");
    };
    let Change::Known(its) = &tap.change else {
        panic!("{tap:?}");
    };
    assert!(matches!(&**its, Tap::CreateRoom(room) if !room.open));

    // The hub isn't there, and the page comes back to life by itself.
    let not_ready = TapEnd::Refused {
        code: "invalid_state".to_owned(),
        detail: Some(br#"{"retry_after_ms":1000}"#.to_vec()),
        message: None,
    };
    phone.hears(Event::Tapped(tap.number, not_ready));
    let form = |phone: &Phone<Members>| match &*phone.page().its {
        Page::NewRoom(page) => page.clone(),
        other => panic!("{other:?}"),
    };
    let why = Refusal::NotReady;
    let refused = NotMade::Refused { why, whom: None };
    assert_eq!(form(&phone).ended, Some(refused));
    assert!(!form(&phone).can_create);
    phone.now = later(1_000);
    assert_eq!(phone.feature.wake_at(), Some(phone.now.steady));
    phone.hears(Event::Wakes);
    assert!(form(&phone).can_create);

    let orders = phone.hears(Event::Input(PAGE, Did::Create));
    let [Order::Tap(again)] = &orders[..] else {
        panic!("{orders:?}");
    };
    assert_ne!(again.number, tap.number);
    let receipt = br#"{"roomId":"rm_1","eventId":"ev","state":"committed"}"#;
    let orders = phone.hears(Event::Tapped(again.number, TapEnd::Done(receipt.to_vec())));
    let [Order::Ends(PAGE, Some(last))] = &orders[..] else {
        panic!("{orders:?}");
    };
    let Page::Made(made) = &*last.its else {
        panic!("{last:?}");
    };
    assert_eq!((made.room.as_str(), made.is_there), ("rm_1", true));
    assert_eq!(phone.hears(Event::Closed(PAGE)), []);
}

/// "The computer couldn't complete this room action." says nothing about why.
#[test]
fn a_room_that_wasnt_made_for_an_unknown_reason_says_what_the_computer_says() {
    for (code, expected) in [
        ("a_code_of_tomorrow", Some(TOO_OLD.to_owned())),
        ("title_too_long", None),
        // About one Fonso, and nobody can say which.
        ("agent_unknown", Some(TOO_OLD.to_owned())),
    ] {
        let mut phone = Phone::new(Members::new(Random::system()), studio(None));
        phone.hears(Event::Opened(PAGE, Open::NewRoom(Draft::default())));
        phone.hears(Event::Input(PAGE, Did::Title("Release planning".into())));
        let orders = phone.hears(Event::Input(PAGE, Did::Create));
        let [Order::Tap(tap)] = &orders[..] else {
            panic!("{orders:?}");
        };
        phone.hears(Event::Tapped(tap.number, refused_with_a_reason(code)));
        assert_eq!(
            phone.page().refused.as_deref().map(words),
            expected,
            "{code}"
        );
        assert_eq!(phone.page().repair_refused, None);
        // The next try begins without it.
        phone.hears(Event::Input(PAGE, Did::Create));
        assert_eq!(phone.page().refused, None);
    }
}

/// While nobody knows the members, the sheet can only say what stands in the way, and it has that from the room's page.
#[test]
fn the_page_says_why_nothing_comes_of_the_room() {
    let mut dice = Dice::new(1);
    let theirs = Theirs {
        computer: computer(1, "studio", None).key,
        state: RoomState::Active,
        ..Theirs::new(&mut dice)
    };
    let room: RoomId = "rm_1".into();
    let unread = OpenRoom {
        members: None,
        ..theirs.as_read(&room, 0)
    };
    let with = |trouble| Facts {
        room_trouble: trouble,
        ..studio(Some(unread.clone()))
    };
    let refused = with(Some(BoardTrouble::NotOffered));
    let mut phone = Phone::new(Members::new(Random::system()), refused);
    phone.hears(Event::Opened(PAGE, Open::Room(room)));
    assert_eq!(phone.page().trouble, Some(BoardTrouble::NotOffered));
    // With the reason alone the page is another one, and the screen gets it.
    phone.facts = Arc::new(with(None));
    phone.hears(Event::Facts);
    assert_eq!(phone.page().trouble, None);

    // A new room has nothing to do with the one below it.
    phone.facts = Arc::new(with(Some(BoardTrouble::Fails)));
    phone.hears(Event::Opened(PAGE, Open::NewRoom(Draft::default())));
    assert_eq!(phone.page().trouble, None);
}

#[test]
fn a_repair_is_the_only_call_of_its_own() {
    let mut dice = Dice::new(1);
    let theirs = Theirs {
        computer: computer(1, "studio", None).key,
        state: RoomState::Active,
        fault: Some(Fault::Gapped),
        ..Theirs::new(&mut dice)
    };
    let room: RoomId = "rm_1".into();
    let facts = studio(Some(theirs.as_read(&room, 0)));
    let mut phone = Phone::new(Members::new(Random::system()), facts);
    phone.hears(Event::Opened(PAGE, Open::Room(room.clone())));
    let orders = phone.hears(Event::Input(PAGE, Did::Repair));
    let [Order::Tap(tap)] = &orders[..] else {
        panic!("{orders:?}");
    };
    let Change::Call { call, .. } = &tap.change else {
        panic!("{tap:?}");
    };
    let expected = ("rooms.repair", r#"{"roomId":"rm_1"}"#);
    assert_eq!((call.operation, &*call.params), expected);
    let orders = phone.hears(Event::Tapped(tap.number, TapEnd::MayHaveRun));
    assert_eq!(orders, [Order::ReadsRoom(room, 1)]);
}
