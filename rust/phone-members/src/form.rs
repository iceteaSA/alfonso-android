//! The sheet "New room".

use std::collections::BTreeMap;

use phone_causes::Reasons;
use phone_changes::{CreateRoom, Member, Tap, Words};
use phone_merge::ComputerKey;

use crate::{
    events::{Around, Computer, Did, End, Order, TapId},
    limits::{LONGEST_WAIT, Millis, TITLE},
    machine::reasons_of,
    names,
    page::{
        Choice, ComputerChoice, Draft, Joins, Made, Named, NewRoomPage, NotMade, Refusal, TitleIs,
    },
    wire::{self, Receipt},
};

/// Until when each computer has said that it can't make a room yet. It outlives the sheet, because the computer does.
pub(crate) type NotReady = BTreeMap<ComputerKey, Millis>;

/// What stands in the sheet.
#[derive(Debug)]
pub(crate) struct Form {
    draft: Draft,
    search: String,
    /// The person has tried to create it, so a mistake in the title is said from now on.
    has_tried: bool,
    creating: Option<TapId>,
    ended: Option<NotMade>,
    /// What the computer has said about it.
    reasons: Option<Reasons>,
}

impl Form {
    pub(crate) fn new(draft: Draft) -> Self {
        Self {
            draft,
            search: String::new(),
            has_tried: false,
            creating: None,
            ended: None,
            reasons: None,
        }
    }

    /// Once a computer has answered, the room stays with it, or the choice would jump under the finger. One that isn't paired any more
    /// is none.
    pub(crate) fn settles(&mut self, around: &Around) {
        let its = self.draft.computer.as_ref();
        if its.is_some_and(|its| around.computers.iter().all(|one| one.key != *its)) {
            self.draft.computer = None;
            self.ended = None;
        }
        if self.draft.computer.is_none() {
            let mut can = around.computers.iter().filter(|its| can_make(its));
            self.draft.computer = can.find(|its| its.answers).map(|its| its.key.clone());
        }
    }

    /// The computer that makes it now.
    fn on(&self, around: &Around) -> Option<ComputerKey> {
        let first = || {
            let mut all = around.computers.iter();
            let can = all.clone().find(|its| can_make(its));
            can.or_else(|| all.next()).map(|its| its.key.clone())
        };
        self.draft.computer.clone().or_else(first)
    }

    fn title(&self) -> &str {
        self.draft.title.as_ref().map_or("", Words::as_str).trim()
    }

    fn title_is(&self) -> Option<TitleIs> {
        match self.title() {
            "" => Some(TitleIs::Empty),
            title if title.chars().count() > TITLE => Some(TitleIs::TooLong),
            _ => None,
        }
    }

    /// `id` is a new one, for a tap if this leads to one.
    pub(crate) fn hears(
        &mut self,
        did: Did,
        id: TapId,
        around: &Around,
        not_ready: &NotReady,
    ) -> Option<Order> {
        if let Did::Search(text) = did {
            text.as_str().clone_into(&mut self.search);
            return None;
        }
        if self.creating.is_some() {
            return None;
        }
        match did {
            Did::Title(title) => self.draft.title = Some(title),
            Did::Joins(joins) => self.draft.joins = joins,
            Did::Choose(fonso) => {
                let chosen = &mut self.draft.fonsos;
                let before = chosen.len();
                chosen.retain(|its| its.fonso.as_ref() != Some(&fonso));
                if chosen.len() == before
                    && let Some(name) = names::of(&fonso, around)
                {
                    let (fonso, name) = (Some(fonso), Some(name));
                    chosen.push(Named { fonso, name });
                }
            }
            Did::On(computer) => {
                let is_paired = around.computers.iter().any(|its| its.key == computer);
                if is_paired && self.on(around).as_ref() != Some(&computer) {
                    // What the last one has said doesn't hold for this one. Whom the person has chosen stays: a Fonso of another computer
                    // can come into a shared room, and a refusal says if not.
                    self.ended = None;
                    self.draft.computer = Some(computer);
                }
            }
            Did::Create => return self.creates(id, around, not_ready),
            _ => {}
        }
        None
    }

    fn creates(&mut self, id: TapId, around: &Around, not_ready: &NotReady) -> Option<Order> {
        self.has_tried = true;
        if self.title_is().is_some() {
            // The line at the title says it now.
            self.ended = None;
            return None;
        }
        let computer = self.on(around)?;
        if not_ready.contains_key(&computer) || !lets_make(around, &computer) {
            return None;
        }
        self.draft.computer = Some(computer.clone());
        (self.creating, self.ended) = (Some(id), None);
        let members = self
            .draft
            .fonsos
            .iter()
            .filter_map(|its| its.fonso.as_ref());
        let tap = Tap::CreateRoom(CreateRoom {
            title: self.title().into(),
            members: members
                .map(|its| Member::Id(its.as_str().to_owned()))
                .collect(),
            open: self.draft.joins == Joins::Open,
        });
        Some(Order::Tap {
            id,
            computer,
            tap: Box::new(tap),
        })
    }

    /// The end of the tap with this id, if it's the one of this sheet.
    pub(crate) fn ended(
        &mut self,
        id: TapId,
        end: End<'_>,
        around: &Around,
        not_ready: &mut NotReady,
        now: Millis,
    ) -> Option<Made> {
        self.creating.take_if(|creating| *creating == id)?;
        let reasons = reasons_of(&end);
        let refused = |why| NotMade::Refused { why, whom: None };
        let ended = match end {
            End::Answer(body) => match Receipt::read(body) {
                Some(Receipt::Committed(room)) => return self.made(room, true),
                Some(Receipt::Sending(room)) => return self.made(room, false),
                Some(Receipt::Rejected { reason, .. }) => self.refused(&reason, around),
                None => NotMade::NotKnown,
            },
            End::Refused { code, detail } => match wire::wait(detail) {
                Some(wait) if code == "invalid_state" => {
                    let until = now.saturating_add(wait.min(LONGEST_WAIT));
                    if let Some(computer) = &self.draft.computer {
                        not_ready.insert(computer.clone(), until);
                    }
                    refused(Refusal::NotReady)
                }
                _ => self.refused(code, around),
            },
            End::NotSent => refused(Refusal::NotSent),
            End::NotStored { is_full } => refused(Refusal::NotStored { is_full }),
            End::NotKnown => NotMade::NotKnown,
        };
        (self.ended, self.reasons) = (Some(ended), reasons);
        None
    }

    /// What the computer has said about the last try, if the sheet can say only that it didn't work.
    pub(crate) fn unknown_refusal(&self) -> Option<(ComputerKey, &Reasons)> {
        let Some(NotMade::Refused { why, whom }) = &self.ended else {
            return None;
        };
        let reasons = self.reasons.as_ref();
        let reasons = reasons.filter(|_| why.has_no_words(whom.as_ref()))?;
        Some((self.draft.computer.clone()?, reasons))
    }

    fn made(&self, room: phone_merge::RoomId, is_there: bool) -> Option<Made> {
        let computer = self.draft.computer.clone()?;
        Some(Made {
            room,
            computer,
            is_there,
        })
    }

    fn refused(&self, code: &str, around: &Around) -> NotMade {
        let why = wire::refusal(code);
        let is_about_one = matches!(why, Refusal::NotKnownThere | Refusal::NotRightNow);
        let whom = if is_about_one {
            self.whom(around)
        } else {
            None
        };
        NotMade::Refused { why, whom }
    }

    /// Whom a refusal means that is about one Fonso. The computer doesn't say it, so it's only certain when just one was chosen, or when
    /// just one of them isn't on that computer.
    fn whom(&self, around: &Around) -> Option<Named> {
        if let [only] = &self.draft.fonsos[..] {
            return Some(only.clone());
        }
        let lives_there = |its: &&Named| {
            let its = around
                .fonsos
                .iter()
                .find(|one| Some(&one.id) == its.fonso.as_ref());
            its.is_some_and(|its| its.on.is_some() && its.on == self.draft.computer)
        };
        let mut others = self.draft.fonsos.iter().filter(|its| !lives_there(its));
        let first = others.next()?;
        others.next().is_none().then(|| first.clone())
    }

    pub(crate) fn page(&self, around: &Around, not_ready: &NotReady) -> NewRoomPage {
        let computer = self.on(around);
        let is_ready = |its: &ComputerKey| !not_ready.contains_key(its) && lets_make(around, its);
        let named = names::named(around);
        NewRoomPage {
            title_is: self.title_is().filter(|_| self.has_tried),
            computers: (around.computers.iter())
                .map(|its| ComputerChoice {
                    key: its.key.clone(),
                    answers: its.answers,
                    cannot: !can_make(its),
                })
                .collect(),
            knows_nobody: named.is_empty(),
            fonsos: (named.into_iter())
                .filter(|(_, name)| names::fits(name, &self.search))
                .map(|(fonso, name)| Choice {
                    is_chosen: (self.draft.fonsos.iter())
                        .any(|its| its.fonso.as_ref() == Some(&fonso)),
                    fonso,
                    name,
                })
                .collect(),
            is_creating: self.creating.is_some(),
            can_create: self.creating.is_none() && computer.as_ref().is_some_and(is_ready),
            ended: self.ended.clone(),
            draft: self.draft.clone(),
            computer,
        }
    }
}

fn can_make(computer: &Computer) -> bool {
    computer.offers.create != Some(false)
}

/// One that isn't there says nothing against it.
fn lets_make(around: &Around, computer: &ComputerKey) -> bool {
    let its = around.computers.iter().find(|its| &its.key == computer);
    its.is_none_or(can_make)
}
