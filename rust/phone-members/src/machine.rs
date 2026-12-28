//! The object that holds everything: the open page, and what was tapped and has no end yet.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_causes::Reasons;
use phone_changes::{EndRoom, Invite, Leave, Member, Remove, Tap};
use phone_merge::{ComputerKey, FonsoId, RoomId};

use crate::{
    doing::{Doing, Said, Stage, What},
    events::{Around, Computer, Did, End, Event, Offers, Open, Order, TapId},
    form::{Form, NotReady},
    limits::{COPIES, Millis, ROOM_SAYS},
    page::{Act, Deed, How, Look, Made, Named, Note, Page, Refusal, RepairEnd},
    room::{HeldNote, NOT_IN_IT, Seen, Sheet, is_so_already},
    wire::{self, Receipt, Repaired},
};

/// What computers have said about refusals that the screen has no sentence for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnknownRefusals<'a> {
    /// About the new room, or about the [note](crate::RoomPage::note) of the last tap in the open one.
    pub change: Option<(ComputerKey, &'a Reasons)>,
    /// About the repair of the open room.
    pub repair: Option<(ComputerKey, &'a Reasons)>,
}

/// Making a room, and changing who is in one.
///
/// There's one for the whole life of the app, because a tap can outlive its page. See the [crate](crate) for how it's used.
#[derive(Debug, Default)]
pub struct Members {
    around: Around,
    opened: Option<Opened>,
    doings: Vec<Doing>,
    rebuilding: BTreeMap<RoomId, Copying>,
    dismissed: BTreeSet<(RoomId, Arc<str>)>,
    not_ready: NotReady,
    /// The last number that was given to a tap, and the last mark.
    id: u64,
    mark: u64,
    now: Millis,
}

/// A room that its computer copies anew.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Copying {
    /// A reading with this mark is newer than the beginning of the copy, or than the end of the time.
    mark: u64,
    /// The time that it has. `None` as soon as that is over: then a reading with the fault means that it has failed.
    until: Option<Millis>,
}

#[derive(Debug)]
enum Opened {
    NewRoom(Form),
    /// The sheet has done its work, and only has to say it.
    Made(Made),
    Room(Sheet),
}

impl Members {
    /// One without computers and without a page.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes what has happened, and says what has to be done. The [page](Self::page) can be another one afterwards. `now` is on the clock
    /// that only runs forward.
    #[must_use = "the orders have to be done"]
    pub fn handle(&mut self, event: Event<'_>, now: Millis) -> Vec<Order> {
        self.now = self.now.max(now);
        let now = self.now;
        self.not_ready.retain(|_, until| *until > now);
        let mut orders = Vec::new();
        match event {
            Event::Around(around) => self.sees(around, &mut orders),
            Event::Open(open) => {
                self.closes();
                self.opens(open, &mut orders);
            }
            Event::Close => self.closes(),
            Event::Did(did) => self.does(did, &mut orders),
            Event::Ended(id, end) => self.ended(id, end, &mut orders),
            Event::Tick => {}
        }
        self.ends_the_waiting(&mut orders);
        self.settles();
        orders
    }

    /// The moment at which [`Event::Tick`] is to come, unless something else does. `None` when nothing waits for the time.
    pub fn wake_at(&self) -> Option<Millis> {
        let taps = self.doings.iter().filter_map(|its| match its.stage {
            Stage::Done(until) | Stage::Sending(until) => Some(until),
            Stage::Out | Stage::NotKnown(_) => None,
        });
        let pale = self.not_ready.values().copied();
        let pale = pale.filter(|_| matches!(self.opened, Some(Opened::NewRoom(_))));
        let copies = self.rebuilding.values().filter_map(|its| its.until);
        taps.chain(pale).chain(copies).min()
    }

    /// The page that is open, if one is.
    pub fn page(&self) -> Option<Page> {
        Some(match self.opened.as_ref()? {
            Opened::NewRoom(form) => Page::NewRoom(form.page(&self.around, &self.not_ready)),
            Opened::Made(made) => Page::Made(made.clone()),
            Opened::Room(sheet) => Page::Room(self.seen(sheet).page()),
        })
    }

    /// What the computer has said about the refusals on the page for which the screen can say only that it didn't work.
    pub fn unknown_refusals(&self) -> UnknownRefusals<'_> {
        match &self.opened {
            Some(Opened::NewRoom(form)) => UnknownRefusals {
                change: form.unknown_refusal(),
                repair: None,
            },
            Some(Opened::Room(sheet)) => {
                let on = self.seen(sheet).page().computer;
                let about = |reasons: Option<_>| on.clone().zip(reasons);
                let note = sheet.note.as_ref().filter(|held| match held.note.how {
                    How::Refused(why) => why.has_no_words(held.note.whom.as_ref()),
                    _ => false,
                });
                let has_no_words = |end: &RepairEnd| match end {
                    RepairEnd::Refused(why) => why.has_no_words(None),
                    _ => false,
                };
                let is_unknown = sheet.repair_end.as_ref().is_some_and(has_no_words);
                UnknownRefusals {
                    change: about(note.and_then(|held| held.reasons.as_ref())),
                    repair: about(sheet.repair_reasons.as_ref().filter(|_| is_unknown)),
                }
            }
            Some(Opened::Made(_)) | None => UnknownRefusals::default(),
        }
    }

    fn seen<'a>(&'a self, sheet: &'a Sheet) -> Seen<'a> {
        Seen {
            sheet,
            around: &self.around,
            doings: &self.doings,
            rebuilding: &self.rebuilding,
            dismissed: &self.dismissed,
        }
    }

    fn sheet(&self) -> Option<&Sheet> {
        match &self.opened {
            Some(Opened::Room(sheet)) => Some(sheet),
            _ => None,
        }
    }

    fn sheet_mut(&mut self) -> Option<&mut Sheet> {
        match &mut self.opened {
            Some(Opened::Room(sheet)) => Some(sheet),
            _ => None,
        }
    }

    // What is known

    fn sees(&mut self, mut around: Around, orders: &mut Vec<Order>) {
        for computer in &mut around.computers {
            let mut known = self.around.computers.iter();
            if let Some(known) = known.find(|its| its.key == computer.key) {
                computer.offers = newest(known, computer);
            }
        }
        let before = self.looked();
        self.around = around;
        if let Some(Opened::NewRoom(form)) = &mut self.opened {
            form.settles(&self.around);
        }
        if let Some(room) = &self.around.room {
            // What its computer doesn't list any more has done its service.
            let is_listed = |send_id: &Arc<str>| {
                let mut pending = room.pending.iter();
                pending.any(|its| its.send_id.as_ref() == Some(send_id))
            };
            self.dismissed
                .retain(|(its, send_id)| *its != room.room || is_listed(send_id));
        }
        // The room is here only now, or whoever holds it has begun to count anew.
        let now = self.looked();
        if now.is_some_and(|now| before.is_none_or(|before| now < before)) {
            self.reads_what_nobody_knows(orders);
        }
    }

    /// The mark of the last answer of the open room. `None` while the room isn't known.
    fn looked(&self) -> Option<u64> {
        let seen = self.seen(self.sheet()?);
        seen.here().map(|here| here.looked)
    }

    /// What waits for the room's word has it read once more.
    fn reads_what_nobody_knows(&mut self, orders: &mut Vec<Order>) {
        let Some(sheet) = self.sheet() else { return };
        let Some(here) = self.seen(sheet).here() else {
            return;
        };
        let marks = self.doings.iter().filter(|its| its.room == here.room);
        let marks = marks.filter_map(|its| match its.stage {
            Stage::NotKnown(mark) => Some(mark),
            _ => None,
        });
        let marks = marks.chain(self.rebuilding.get(&here.room).map(|its| its.mark));
        if let Some(mark) = marks.max().filter(|mark| here.looked < *mark) {
            let room = here.room.clone();
            orders.push(Order::Read { room, mark });
        }
    }

    // The pages

    fn opens(&mut self, open: Open, orders: &mut Vec<Order>) {
        self.opened = Some(match open {
            Open::NewRoom(draft) => {
                let mut form = Form::new(draft);
                form.settles(&self.around);
                Opened::NewRoom(form)
            }
            Open::Room(room) => Opened::Room(Sheet {
                room,
                look: Look::Nothing,
                search: String::new(),
                note: None,
                repair_end: None,
                repair_reasons: None,
            }),
        });
        self.reads_what_nobody_knows(orders);
    }

    /// What has an end already is over with the page: when it opens again, the room is read, and says how it stands.
    fn closes(&mut self) {
        self.opened = None;
        self.doings.retain(|its| its.stage == Stage::Out);
    }

    fn next_id(&mut self) -> TapId {
        self.id += 1;
        TapId(self.id)
    }

    fn does(&mut self, did: Did, orders: &mut Vec<Order>) {
        let id = self.next_id();
        match &mut self.opened {
            Some(Opened::NewRoom(form)) => {
                orders.extend(form.hears(did, id, &self.around, &self.not_ready));
            }
            Some(Opened::Room(_)) => self.does_in_the_room(did, id, orders),
            Some(Opened::Made(_)) | None => {}
        }
    }

    fn does_in_the_room(&mut self, did: Did, id: TapId, orders: &mut Vec<Order>) {
        let Some(sheet) = self.sheet() else { return };
        let seen = self.seen(sheet);
        let room = sheet.room.clone();
        let text = || room.as_str().to_owned();
        // A button that isn't there any more, or is pale by now, was tapped a moment too late.
        let (what, tap) = match did {
            Did::Search(text) => {
                if let Some(sheet) = self.sheet_mut() {
                    text.as_str().clone_into(&mut sheet.search);
                }
                return;
            }
            Did::Look(look) => return self.looks(look),
            Did::Dismiss(send_id) => return self.dismisses(&send_id, orders),
            Did::Invite(fonso) => {
                let members = seen.members();
                let members = members.filter(|_| seen.may_invite());
                let candidates = members.map(|members| seen.candidates(&members));
                let mut candidates = candidates.into_iter().flatten();
                let Some((fonso, name)) = candidates.find(|(its, _)| *its == fonso) else {
                    return;
                };
                let tap = Tap::Invite(Invite {
                    room: text(),
                    member: member(&fonso),
                });
                let whom = Named {
                    fonso: Some(fonso),
                    name: Some(name),
                };
                (What::Deed(Deed::Invite, Some(whom)), Some(tap))
            }
            Did::Remove(fonso) => {
                let is_it = |row: &crate::page::MemberRow| {
                    row.fonso.as_ref() == Some(&fonso) && row.remove == Act::Offered
                };
                let rows = seen.members().unwrap_or_default();
                let Some(row) = rows.into_iter().find(is_it) else {
                    return;
                };
                let tap = Tap::Remove(Remove {
                    room: text(),
                    member: member(&fonso),
                });
                let whom = Named {
                    fonso: Some(fonso),
                    name: row.name,
                };
                (What::Deed(Deed::Remove, Some(whom)), Some(tap))
            }
            Did::Leave if seen.leave() == Act::Offered => {
                let tap = Tap::Leave(Leave { room: text() });
                (What::Deed(Deed::Leave, None), Some(tap))
            }
            Did::End if seen.end() == Act::Offered => {
                let tap = Tap::EndRoom(EndRoom { room: text() });
                (What::Deed(Deed::End, None), Some(tap))
            }
            Did::Repair if seen.repair() == Act::Offered => (What::Repair, None),
            _ => return,
        };
        let Some(here) = seen.here() else { return };
        let computer = here.computer.clone();
        self.doings.push(Doing {
            id,
            room: room.clone(),
            stage: Stage::Out,
            what: what.clone(),
        });
        orders.push(match tap {
            Some(tap) => Order::Tap {
                id,
                computer,
                tap: Box::new(tap),
            },
            None => Order::Repair {
                params: wire::repair(&room),
                id,
                computer,
                room,
            },
        });
        if let Some(sheet) = self.sheet_mut() {
            match what {
                What::Repair => sheet.repair_end = None,
                What::Deed(deed, _) => {
                    sheet.note = None;
                    if deed == Deed::Invite {
                        // One tap invites one and leads back. Above the members stands how it goes.
                        sheet.look = Look::Members;
                        sheet.search.clear();
                    }
                }
            }
        }
    }

    fn looks(&mut self, look: Look) {
        let Some(sheet) = self.sheet_mut() else {
            return;
        };
        if sheet.look == look {
            return;
        }
        sheet.look = look;
        sheet.search.clear();
        // Something that isn't known yet has to stay until it is.
        let is_open = |note: &mut HeldNote| note.note.how != How::NotKnown;
        sheet.note.take_if(is_open);
    }

    fn dismisses(&mut self, send_id: &Arc<str>, orders: &mut Vec<Order>) {
        let Some(sheet) = self.sheet() else { return };
        let seen = self.seen(sheet);
        let Some(here) = seen.here() else { return };
        let members = seen.members().unwrap_or_default();
        let refused = seen.refused(&members);
        if refused
            .iter()
            .all(|its| its.send_id.as_ref() != Some(send_id))
        {
            return;
        }
        let (computer, room) = (here.computer.clone(), here.room.clone());
        self.dismissed.insert((room.clone(), send_id.clone()));
        orders.push(Order::Dismiss {
            computer,
            room,
            send_id: send_id.clone(),
        });
    }

    // The ends

    fn ended(&mut self, id: TapId, end: End<'_>, orders: &mut Vec<Order>) {
        let Some(at) = self.doings.iter().position(|its| its.id == id) else {
            if let Some(Opened::NewRoom(form)) = &mut self.opened
                && let Some(made) = form.ended(id, end, &self.around, &mut self.not_ready, self.now)
            {
                self.opened = Some(Opened::Made(made));
            }
            return;
        };
        let its = self.doings.remove(at);
        // Whatever has come of it, the room says it, and nobody has to wait until its watch does.
        let nothing_left = matches!(end, End::NotSent | End::NotStored { .. });
        self.mark += u64::from(!nothing_left);
        let mark = self.mark;
        let is_open = self.sheet().is_some_and(|sheet| sheet.room == its.room);
        let stage = match its.what.clone() {
            What::Repair => self.is_repaired(&its.room, end, is_open),
            What::Deed(deed, whom) => {
                let reasons = reasons_of(&end);
                let (how, stage, event) = self.is_done(deed, end);
                if is_open && let (Some(how), Some(sheet)) = (how, self.sheet_mut()) {
                    let note = Note { deed, whom, how };
                    let by = id;
                    sheet.note = Some(HeldNote {
                        by,
                        note,
                        event,
                        reasons,
                    });
                }
                stage
            }
        };
        if !is_open {
            return;
        }
        if !nothing_left {
            let room = its.room.clone();
            orders.push(Order::Read { room, mark });
        }
        if let Some(stage) = stage {
            self.doings.push(Doing { stage, ..its });
        }
    }

    /// The note about the end of a tap, for what it still waits, and the event that it would have been.
    fn is_done(&self, deed: Deed, end: End<'_>) -> (Option<How>, Option<Stage>, Option<Arc<str>>) {
        let until = self.now + ROOM_SAYS;
        let refused = |code: &str| match deed {
            // They are out of it, and that's what they wanted.
            Deed::Leave if code == NOT_IN_IT => How::Done,
            deed if is_so_already(deed, code) => How::Already,
            _ => How::Refused(wire::refusal(code)),
        };
        let not_known = (Some(How::NotKnown), Some(Stage::NotKnown(self.mark)), None);
        let nothing = |why| (Some(How::Refused(why)), None, None);
        match end {
            End::Answer(body) => match Receipt::read(body) {
                Some(Receipt::Committed(_)) => (Some(How::Done), Some(Stage::Done(until)), None),
                // "Done" is said when the room says it.
                Some(Receipt::Sending(_)) => (None, Some(Stage::Sending(until)), None),
                Some(Receipt::Rejected { reason, event }) => {
                    let how = refused(&reason);
                    // What isn't a refusal for the person isn't listed as one either.
                    let event = event.filter(|_| matches!(how, How::Refused(_)));
                    (Some(how), None, event)
                }
                None => not_known,
            },
            End::Refused { code, .. } => (Some(refused(code)), None, None),
            End::NotSent => nothing(Refusal::NotSent),
            End::NotStored { is_full } => nothing(Refusal::NotStored { is_full }),
            End::NotKnown => not_known,
        }
    }

    /// The end of a repair. It never goes a second time.
    fn is_repaired(&mut self, room: &RoomId, end: End<'_>, is_open: bool) -> Option<Stage> {
        let reasons = reasons_of(&end);
        let ended = match end {
            End::Answer(body) => match Repaired::read(body) {
                Some(Repaired::KeptLocal) => RepairEnd::KeptLocal,
                Some(Repaired::Rebuilding) => {
                    // This stays when the page is closed: the room can be gone for a while.
                    let its = Copying {
                        mark: self.mark,
                        until: Some(self.now + COPIES),
                    };
                    self.rebuilding.insert(room.clone(), its);
                    if let Some(sheet) = self.sheet_mut().filter(|_| is_open) {
                        sheet.repair_end = None;
                    }
                    return None;
                }
                None => RepairEnd::NotKnown,
            },
            End::Refused { code, .. } => match code {
                "room_not_damaged" => RepairEnd::NotNeeded,
                "room_repair_in_progress" => RepairEnd::AlreadyRunning,
                code => RepairEnd::Refused(wire::refusal(code)),
            },
            End::NotSent => RepairEnd::Refused(Refusal::NotSent),
            End::NotStored { is_full } => RepairEnd::Refused(Refusal::NotStored { is_full }),
            End::NotKnown => RepairEnd::NotKnown,
        };
        if let Some(sheet) = self.sheet_mut().filter(|_| is_open) {
            (sheet.repair_end, sheet.repair_reasons) = (Some(ended), reasons);
        }
        (ended == RepairEnd::NotKnown).then_some(Stage::NotKnown(self.mark))
    }

    /// A copy that isn't finished by now may have failed. Only a new reading says it, and when its page is closed, that comes with the page.
    fn ends_the_waiting(&mut self, orders: &mut Vec<Order>) {
        let (now, before) = (self.now, self.mark);
        for its in self.rebuilding.values_mut() {
            if its.until.take_if(|until| *until <= now).is_some() {
                self.mark += 1;
                its.mark = self.mark;
            }
        }
        if self.mark > before {
            self.reads_what_nobody_knows(orders);
        }
    }

    /// Looks what the room says to everything that waits for its word.
    fn settles(&mut self) {
        let here = self.around.room.clone();
        if let Some(here) = &here {
            let is_over = |its: &Copying| {
                here.looked >= its.mark && (here.fault.is_none() || its.until.is_none())
            };
            if self.rebuilding.get(&here.room).is_some_and(is_over) {
                self.rebuilding.remove(&here.room);
            }
        }
        let mut open = std::mem::take(&mut self.doings);
        open.retain(|its| {
            if its.stage == Stage::Out {
                return true;
            }
            let room = here.as_deref().filter(|here| here.room == its.room);
            let said = its.heard(room, &self.around, self.now);
            if said != Said::Nothing {
                self.is_settled(its, said);
            }
            said == Said::Nothing
        });
        self.doings = open;
    }

    /// The room has had its word, and the note says the same.
    fn is_settled(&mut self, its: &Doing, said: Said) {
        let Some(sheet) = self.sheet_mut() else {
            return;
        };
        let (deed, whom) = match &its.what {
            What::Repair => {
                // How it was repaired nobody knows. The line about the fault is gone, or it stands there with its button.
                sheet.repair_end.take_if(|end| *end == RepairEnd::NotKnown);
                return;
            }
            What::Deed(deed, whom) => (*deed, whom.clone()),
        };
        let is_its = sheet.note.as_ref().is_none_or(|note| note.by == its.id);
        if !is_its {
            // The person has gone on to something else.
            return;
        }
        sheet.note = match said {
            Said::Yes => Some(HeldNote {
                by: its.id,
                note: Note {
                    deed,
                    whom,
                    how: How::Done,
                },
                event: None,
                reasons: None,
            }),
            Said::No | Said::Nothing => None,
        };
    }
}

/// What the computer says about a refusal.
pub(crate) fn reasons_of(end: &End<'_>) -> Option<Reasons> {
    match end {
        End::Refused { detail, .. } => Reasons::of((*detail)?),
        _ => None,
    }
}

fn member(fonso: &FonsoId) -> Member {
    // By its id: two Fonsos can have the same name.
    Member::Id(fonso.as_str().to_owned())
}

/// What a computer offers, with its last word for what it says nothing about now.
fn newest(known: &Computer, now: &Computer) -> Offers {
    let (old, new) = (known.offers, now.offers);
    Offers {
        create: new.create.or(old.create),
        invite: new.invite.or(old.invite),
        remove: new.remove.or(old.remove),
        leave: new.leave.or(old.leave),
        end: new.end.or(old.end),
        repair: new.repair.or(old.repair),
    }
}
