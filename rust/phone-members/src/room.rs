//! The page of an open room: its members, what is under way, and which buttons there are.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_causes::Reasons;
use phone_merge::{FonsoId, RoomId};
use phone_rooms::{MakingState, OpenRoom, PendingChange, RoomKind, RoomState};

use crate::{
    doing::{Doing, Stage, What, key_of, who},
    events::{Around, Offers, TapId},
    machine::Copying,
    names,
    page::{
        Act, Choice, Deed, Inviting, Look, MemberRow, Named, Note, Refusal, RefusedChange, Repair,
        RepairEnd, RoomPage,
    },
    wire,
};

/// The code for somebody who isn't in the room. For the person who wanted to leave it, that's as good as done.
pub(crate) const NOT_IN_IT: &str = "unknown_member";

/// What the page remembers beside the taps, until it's closed.
#[derive(Debug)]
pub(crate) struct Sheet {
    pub room: RoomId,
    pub look: Look,
    pub search: String,
    pub note: Option<HeldNote>,
    pub repair_end: Option<RepairEnd>,
    /// What the computer has said about a repair that it refused.
    pub repair_reasons: Option<Reasons>,
}

#[derive(Debug)]
pub(crate) struct HeldNote {
    /// The tap that it's about.
    pub by: TapId,
    pub note: Note,
    /// The event that the tap would have been. When the room lists it as refused itself, the same isn't said twice.
    pub event: Option<Arc<str>>,
    /// What the computer has said about it, if it was refused.
    pub reasons: Option<Reasons>,
}

/// Everything that the page of a room is made of.
pub(crate) struct Seen<'a> {
    pub sheet: &'a Sheet,
    pub around: &'a Around,
    pub doings: &'a [Doing],
    /// The rooms that are being copied anew.
    pub rebuilding: &'a BTreeMap<RoomId, Copying>,
    /// Refusals that the person has put away and that the computer may still list.
    pub dismissed: &'a BTreeSet<(RoomId, Arc<str>)>,
}

impl<'a> Seen<'a> {
    /// The open room, if it's the one of this page.
    pub(crate) fn here(&self) -> Option<&'a OpenRoom> {
        let room = self.around.room.as_deref()?;
        (room.room == self.sheet.room).then_some(room)
    }

    fn offers(&self) -> Offers {
        let its = self.here().and_then(|here| {
            let mut computers = self.around.computers.iter();
            computers.find(|its| its.key == here.computer)
        });
        its.map(|its| its.offers).unwrap_or_default()
    }

    fn doings(&self) -> impl Iterator<Item = &'a Doing> {
        let room = &self.sheet.room;
        self.doings.iter().filter(move |its| its.room == *room)
    }

    fn act(&self, deed: Deed, is_offered: bool) -> Act {
        if self.doings().any(|its| its.is(deed)) {
            Act::UnderWay
        } else if is_offered {
            Act::Offered
        } else {
            Act::No
        }
    }

    pub(crate) fn takes_members(&self) -> bool {
        let state = self.here().map(|here| here.state);
        matches!(state, Some(RoomState::Active | RoomState::Convened))
    }

    pub(crate) fn may_invite(&self) -> bool {
        self.takes_members() && self.offers().invite == Some(true)
    }

    pub(crate) fn leave(&self) -> Act {
        let may = self.here().is_some_and(|here| here.may_leave);
        let is_waiting = self.here().is_some_and(|here| {
            let mut pending = here.pending.iter();
            pending.any(|its| its.what == PendingChange::Leave && !is_refused(&its.state))
        });
        match self.act(Deed::Leave, may && self.offers().leave == Some(true)) {
            Act::Offered if is_waiting => Act::UnderWay,
            act => act,
        }
    }

    pub(crate) fn end(&self) -> Act {
        let may = self
            .here()
            .is_some_and(|here| here.kind == RoomKind::Channel && here.state == RoomState::Active);
        self.act(Deed::End, may && self.offers().end == Some(true))
    }

    pub(crate) fn repair(&self) -> Act {
        let has_fault = self.here().is_some_and(|here| here.fault.is_some());
        if self.doings().any(|its| its.what == What::Repair) {
            Act::UnderWay
        } else if self.rebuilding.contains_key(&self.sheet.room) || !has_fault {
            Act::No
        } else if self.offers().repair == Some(true) {
            Act::Offered
        } else {
            Act::No
        }
    }

    /// The members as the page shows them. `None` until all of them are known.
    pub(crate) fn members(&self) -> Option<Vec<MemberRow>> {
        let members = self.here()?.members.as_ref()?;
        let may_remove = self.takes_members() && self.offers().remove == Some(true);
        let is_removing = self.doings().any(|its| its.is(Deed::Remove));
        let rows = members.iter().map(|member| {
            let fonso = who(member, self.around);
            let known = fonso.as_ref().and_then(|its| names::of(its, self.around));
            let remove = match &fonso {
                Some(fonso) if !member.is_chair => {
                    let mut doings = self.doings();
                    if doings.any(|its| its.is_about(Deed::Remove, fonso)) {
                        Act::UnderWay
                    } else if may_remove && !is_removing {
                        Act::Offered
                    } else {
                        Act::No
                    }
                }
                _ => Act::No,
            };
            MemberRow {
                key: key_of(member),
                name: known.or_else(|| member.name.clone()),
                is_you: member.is_you,
                is_chair: member.is_chair,
                rsvp: member.rsvp,
                is_present: member.is_present,
                fonso,
                remove,
            }
        });
        let mut rows: Vec<MemberRow> = rows.collect();
        rows.sort_by_cached_key(|row| {
            let name = row.name.as_ref().map(|name| name.to_lowercase());
            // Somebody without a name comes behind all others.
            let name = (name.is_none(), name);
            (row.is_you, !row.is_chair, name, row.key.clone())
        });
        rows.dedup_by(|one, other| one.key == other.key);
        Some(rows)
    }

    /// Whom the person has invited and the room doesn't name yet: by the room's own word, and those whose tap is still out.
    pub(crate) fn inviting(&self, members: &[MemberRow]) -> Vec<Inviting> {
        let is_in = |whom: &Named| {
            let is_it = |row: &MemberRow| match &whom.fonso {
                Some(fonso) => row.fonso.as_ref() == Some(fonso),
                None => whom.name.is_some() && row.name == whom.name,
            };
            members.iter().any(is_it)
        };
        let mut all: Vec<Inviting> = Vec::new();
        let mut adds = |its: Inviting| {
            let is_there = |one: &Inviting| match (&one.whom.fonso, &its.whom.fonso) {
                (Some(one), Some(other)) => one == other,
                _ => one.whom.name == its.whom.name,
            };
            if !is_in(&its.whom) && !all.iter().any(is_there) {
                all.push(its);
            }
        };
        for its in self.here().iter().flat_map(|here| here.pending.iter()) {
            let PendingChange::Invite { fonso, name } = &its.what else {
                continue;
            };
            let waits_for = match &its.state {
                MakingState::OnItsWay { waits_for } => *waits_for,
                MakingState::Unknown => None,
                MakingState::Refused { .. } => continue,
            };
            adds(Inviting {
                whom: self.named(fonso.as_ref(), name.as_ref()),
                waits_for,
            });
        }
        let out = self.doings().filter(|its| {
            // One that is done says so in the note, and one of which nobody knows anything isn't under way.
            its.is(Deed::Invite) && matches!(its.stage, Stage::Out | Stage::Sending(_))
        });
        for whom in out.filter_map(Doing::whom) {
            adds(Inviting {
                whom: whom.clone(),
                waits_for: None,
            });
        }
        all.sort_by_cached_key(|its| {
            let name = its.whom.name.as_ref().map(|name| name.to_lowercase());
            (name.is_none(), name, its.whom.fonso.clone())
        });
        all
    }

    /// The phone's name for a Fonso, or the one that the room has.
    fn named(&self, fonso: Option<&FonsoId>, name: Option<&Arc<str>>) -> Named {
        let known = fonso.and_then(|its| names::of(its, self.around));
        Named {
            fonso: fonso.cloned(),
            name: known.or_else(|| name.cloned()),
        }
    }

    /// What was refused and the person hasn't put away.
    pub(crate) fn refused(&self, members: &[MemberRow]) -> Vec<RefusedChange> {
        let mut all = Vec::new();
        for its in self.here().iter().flat_map(|here| here.pending.iter()) {
            let MakingState::Refused { reason } = &its.state else {
                continue;
            };
            let is_dismissed = its.send_id.as_ref().is_some_and(|send_id| {
                let its = (self.sheet.room.clone(), send_id.clone());
                self.dismissed.contains(&its)
            });
            let reason = reason.as_deref().unwrap_or_default();
            let (deed, whom) = match &its.what {
                // They are out of it, and that's what they wanted.
                PendingChange::Leave if reason == NOT_IN_IT => continue,
                PendingChange::Leave => (Deed::Leave, None),
                PendingChange::Invite { fonso, name } => {
                    // By now they have come another way.
                    if fonso.is_some() && members.iter().any(|row| row.fonso == *fonso) {
                        continue;
                    }
                    let whom = self.named(fonso.as_ref(), name.as_ref());
                    (Deed::Invite, Some(whom))
                }
            };
            if !is_dismissed {
                all.push(RefusedChange {
                    send_id: its.send_id.clone(),
                    deed,
                    whom,
                    why: wire::refusal(reason),
                });
            }
        }
        all
    }

    /// Everybody with a name who isn't in the room and isn't being invited, by name.
    pub(crate) fn candidates(&self, members: &[MemberRow]) -> Vec<(FonsoId, Arc<str>)> {
        let inviting = self.inviting(members);
        let mut all = names::named(self.around);
        all.retain(|(fonso, _)| {
            let is_in = members.iter().any(|row| row.fonso.as_ref() == Some(fonso));
            let is_invited = inviting
                .iter()
                .any(|its| its.whom.fonso.as_ref() == Some(fonso));
            let is_tapped = self.doings().any(|its| its.is_about(Deed::Invite, fonso));
            !is_in && !is_invited && !is_tapped
        });
        all
    }

    fn note(&self) -> Option<Note> {
        let held = self.sheet.note.as_ref()?;
        let is_listed = held.event.is_some()
            && self.here().is_some_and(|here| {
                let mut pending = here.pending.iter();
                pending.any(|its| its.event == held.event && is_refused(&its.state))
            });
        (!is_listed).then(|| held.note.clone())
    }

    pub(crate) fn page(&self) -> RoomPage {
        let here = self.here();
        let members = self.members();
        let known = members.as_deref().unwrap_or_default();
        // Before everybody is known, nobody can say who isn't in it.
        let candidates = match (self.sheet.look, &members) {
            (Look::Invite, Some(known)) if self.may_invite() => Some(self.candidates(known)),
            _ => None,
        };
        RoomPage {
            room: self.sheet.room.clone(),
            computer: here.map(|here| here.computer.clone()),
            title: here.and_then(|here| here.title.clone()),
            kind: here.map(|here| here.kind).unwrap_or_default(),
            state: here.map(|here| here.state).unwrap_or_default(),
            look: self.sheet.look,
            inviting: self.inviting(known),
            refused: self.refused(known),
            may_invite: self.may_invite() && members.is_some(),
            everybody_is_in: candidates.as_ref().is_some_and(Vec::is_empty),
            candidates: (candidates.unwrap_or_default().into_iter())
                .filter(|(_, name)| names::fits(name, &self.sheet.search))
                .map(|(fonso, name)| Choice {
                    fonso,
                    name,
                    is_chosen: false,
                })
                .collect(),
            leave: self.leave(),
            end: self.end(),
            note: self.note(),
            repair: Repair {
                act: self.repair(),
                is_rebuilding: self.rebuilding.contains_key(&self.sheet.room),
                ended: self.sheet.repair_end,
            },
            members,
        }
    }
}

fn is_refused(state: &MakingState) -> bool {
    matches!(state, MakingState::Refused { .. })
}

/// The refusals of a tap that say that it's so already.
pub(crate) fn is_so_already(deed: Deed, code: &str) -> bool {
    match deed {
        Deed::Invite => code == "already_exists",
        Deed::Remove => code == NOT_IN_IT,
        Deed::End => wire::refusal(code) == Refusal::HasEnded,
        Deed::Leave => false,
    }
}
