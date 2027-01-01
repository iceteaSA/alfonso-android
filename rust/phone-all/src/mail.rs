//! Connects one copy of the shared Mail rules per visited Fonso to the core.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

use phone_feature::{
    Change, ComputerId, ComputerKey, Dispatch, Event, Facts, Feature, FonsoId, Key, LONGEST_CHECK,
    Lane, Millis, Now, Number, Order, PageNumber, Random, Session, Tap,
};
use phone_mail::{Catalog, Controls, MailPage, OnMail, Private, SideEffect, rules};
use rules::wire::{COMMIT, PREPARE};
use rules::{Do, Event as Heard, Lost, Standing, Watched};

const PATIENCE: Millis = 30_000;
const LINGER: Millis = 60_000;
const COMMIT_QUESTIONS: phone_feature::ExpectedQuestions = &[
    (phone_wire::services::ENTORHINAL, "ask_mail_assign"),
    (phone_wire::services::ENTORHINAL, "ask_mail_move"),
    (phone_wire::services::ENTORHINAL, "ask_mail_widen"),
    (
        phone_wire::services::ENTORHINAL,
        "ask_mail_assign_and_limit",
    ),
    (phone_wire::services::ENTORHINAL, "ask_mail_move_and_limit"),
];
type Orders = Vec<Order<OpenMail, MailPage>>;

/// A visit to Mail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenMail {
    /// Whose mail.
    pub fonso: FonsoId,
    /// The row below the chat, or Mail itself.
    pub place: MailPlace,
}

/// Which part of Mail has a visit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MailPlace {
    /// Only the Fonso's row is visible.
    Row,
    /// The person opened the Mail page.
    Page,
}

/// Mail's state in one account and life of the core.
#[derive(Debug, Default)]
pub struct Mail {
    catalog: Catalog,
    visits: BTreeMap<FonsoId, Visit>,
    active: Option<(PageNumber, OpenMail)>,
    controls: Controls,
    next: u64,
    pending: BTreeMap<Number, Pending>,
    names: Vec<rules::facts::Fonso>,
    known: BTreeSet<FonsoId>,
    last_facts: Option<Arc<Facts>>,
    in_front: bool,
    left_front: Option<Millis>,
}

#[derive(Debug)]
struct Visit {
    mail: rules::Mail,
    name: rules::facts::Fonso,
    computers: Vec<rules::Computer>,
    sessions: BTreeMap<String, Session>,
    standing: Option<(String, Standing)>,
    home: Option<String>,
    names: Vec<rules::facts::Fonso>,
    rests_until: Option<Millis>,
    pending_find: bool,
    pending_keep: Option<Option<Private>>,
    // The last press that can authorize a tap, and the session on which its review answered.
    until: Option<Millis>,
    reviews: BTreeMap<ComputerId, Session>,
    effect: Option<(u64, SideEffect)>,
    help: bool,
    approval_front: Option<ComputerKey>,
    drawn: Option<MailPage>,
    last_page: Option<rules::Page>,
    words_on: Option<(sentences::Language, u32)>,
    was_changing: bool,
}

#[derive(Debug)]
struct Pending {
    fonso: FonsoId,
    local: u64,
    kind: Kind,
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Ask {
        review: Option<(ComputerId, Session)>,
    },
    Watch,
    Tap {
        computer: ComputerId,
        session: Session,
        until: Millis,
        started: bool,
    },
}

fn saved(fonso: &FonsoId) -> Key {
    Key::sealed(fonso.as_str())
}

fn rule_time(now: Now) -> rules::Now {
    rules::Now {
        wall: now.real,
        steady: now.steady.try_into().unwrap_or_default(),
    }
}

fn name(fonso: &phone_feature::Fonso) -> rules::facts::Fonso {
    rules::facts::Fonso {
        id: fonso.id.as_str().into(),
        name: fonso.name.as_deref().unwrap_or_default().into(),
    }
}

impl Visit {
    fn new(fonso: &FonsoId, facts: &Facts) -> Self {
        let name = facts
            .fonso(fonso)
            .map(name)
            .unwrap_or_else(|| rules::facts::Fonso {
                id: fonso.as_str().into(),
                name: Private::default(),
            });
        Self {
            mail: rules::Mail::new(
                name.clone(),
                rules::On {
                    device: rules::Device::AndroidPhone,
                },
            ),
            name,
            computers: Vec::new(),
            sessions: BTreeMap::new(),
            standing: None,
            home: None,
            names: Vec::new(),
            rests_until: None,
            pending_find: true,
            pending_keep: None,
            until: None,
            reviews: BTreeMap::new(),
            effect: None,
            help: false,
            approval_front: None,
            drawn: None,
            last_page: None,
            words_on: None,
            was_changing: false,
        }
    }
}

impl Mail {
    fn visit(&self, id: &FonsoId) -> Option<(PageNumber, MailPlace)> {
        self.active
            .as_ref()
            .and_then(|(number, open)| (open.fonso == *id).then_some((*number, open.place)))
    }

    fn give(&mut self, fonso: &FonsoId, local: u64, kind: Kind) -> Number {
        self.next += 1;
        let number = Number(self.next);
        self.pending.insert(
            number,
            Pending {
                fonso: fonso.clone(),
                local,
                kind,
            },
        );
        number
    }

    fn hand_in(&mut self, id: &FonsoId, event: Heard, now: Now, out: &mut Orders) {
        let Some(mut visit) = self.visits.remove(id) else {
            return;
        };
        self.tells(id, &mut visit, event, now, out);
        self.visits.insert(id.clone(), visit);
    }

    fn tells(&mut self, id: &FonsoId, visit: &mut Visit, event: Heard, now: Now, out: &mut Orders) {
        let mut events = VecDeque::from([event]);
        while let Some(event) = events.pop_front() {
            for action in visit.mail.handle(rule_time(now), event) {
                if let Err(event) = self.order(id, visit, action, out) {
                    events.push_back(event);
                }
            }
        }
        visit.was_changing |= visit.mail.is_changing();
    }

    fn order(
        &mut self,
        id: &FonsoId,
        visit: &mut Visit,
        action: Do,
        out: &mut Orders,
    ) -> Result<(), Heard> {
        match action {
            Do::Ask {
                number,
                computer,
                operation,
                body,
                checks,
            } => {
                let lost = || Heard::Answer {
                    number,
                    answer: Err(Lost::NotSent),
                };
                let call = phone_mail::call(operation, &body).ok_or_else(lost)?;
                let route = self.catalog.get(&computer).ok_or_else(lost)?;
                let (computer, session) = (route.id, route.session.ok_or_else(lost)?);
                if phone_mail::CHANGES.contains(&(operation.part, operation.name)) {
                    let until = visit.until.ok_or_else(lost)?;
                    if operation == COMMIT && visit.reviews.get(&computer) != Some(&session) {
                        return Err(lost());
                    }
                    let number = self.give(
                        id,
                        number,
                        Kind::Tap {
                            computer,
                            session,
                            until,
                            started: false,
                        },
                    );
                    out.push(Order::TapOnce(Tap {
                        computer,
                        number,
                        until: Some(until),
                        change: Change::Call {
                            expects: if checks && operation == COMMIT {
                                COMMIT_QUESTIONS
                            } else {
                                &[]
                            },
                            call,
                            lane: Lane::InTurn("mail".into()),
                            check: checks.then_some(LONGEST_CHECK),
                        },
                    }));
                } else if !checks {
                    let review = (operation == PREPARE).then_some((computer, session));
                    let number = self.give(id, number, Kind::Ask { review });
                    out.push(Order::Ask {
                        number,
                        session,
                        call,
                        patience: PATIENCE,
                    });
                } else {
                    return Err(lost());
                }
            }
            Do::Watch {
                number,
                computer,
                operation,
                body,
            } => {
                let lost = || Heard::Changed(Watched::Ended(number));
                let call = phone_mail::call(operation, &body).ok_or_else(lost)?;
                let session = self
                    .catalog
                    .get(&computer)
                    .and_then(|it| it.session)
                    .ok_or_else(lost)?;
                let number = self.give(id, number, Kind::Watch);
                out.push(Order::Watch {
                    number,
                    session,
                    call,
                });
            }
            Do::Unwatch { number } => {
                let found = self
                    .pending
                    .iter()
                    .find(|(_, pending)| {
                        pending.fonso == *id
                            && pending.local == number
                            && matches!(pending.kind, Kind::Watch)
                    })
                    .map(|(number, _)| *number);
                if let Some(number) = found {
                    self.pending.remove(&number);
                    out.push(Order::Forget(number));
                }
            }
            Do::Keep(text) => self.keep(id, visit, Some(text.into()), out),
            Do::Forget => self.keep(id, visit, None, out),
            Do::OpenSignIns {
                computer,
                credential,
            } => {
                if let Some(route) = self
                    .catalog
                    .get(&computer)
                    .filter(|route| route.facts.signs_in)
                {
                    self.effect(
                        visit,
                        SideEffect::SignIns {
                            computer: route.key.clone(),
                            credential,
                        },
                    );
                }
            }
            Do::OpenGmail { address } => self.effect(visit, SideEffect::gmail(address)),
            Do::OpenHelp => {
                // Render after the rules have accepted current facts and the page's language is known.
                visit.help = true;
            }
            Do::Close => {
                if let Some((number, MailPlace::Page)) = self.visit(id) {
                    out.push(Order::Ends(number, None));
                }
            }
        }
        Ok(())
    }

    fn keep(&self, id: &FonsoId, visit: &mut Visit, text: Option<Private>, out: &mut Orders) {
        if visit.pending_find {
            visit.pending_keep = Some(text);
        } else if self.known.contains(id) || text.is_none() {
            out.push(Order::Keep {
                key: saved(id),
                about: None,
                value: text.map(|text| text.as_str().as_bytes().to_vec()),
            });
        }
    }

    fn effect(&mut self, visit: &mut Visit, effect: SideEffect) {
        visit.effect = Some((self.controls.next_number(), effect));
    }

    fn sync(&mut self, facts: &Facts, now: Now, out: &mut Orders) {
        self.catalog.update(&facts.computers);
        self.names = facts.fonsos.iter().map(name).collect();
        let known: BTreeSet<_> = facts.fonsos.iter().map(|one| one.id.clone()).collect();
        // A Fonso absent at startup may still be on a computer that hasn't answered. Only an
        // observed removal or signing out deletes its saved assignment list.
        for gone in self.known.difference(&known) {
            out.push(Order::Keep {
                key: saved(gone),
                about: None,
                value: None,
            });
        }
        self.known = known;
        if self.in_front && !facts.in_front {
            self.left_front = Some(now.steady);
        }
        let returned = !self.in_front
            && facts.in_front
            && self
                .left_front
                .take()
                .is_some_and(|left| now.steady.saturating_sub(left) > PATIENCE);
        self.in_front = facts.in_front;

        // A scheduled tap whose route is over never left on a different one. Tell the rules before
        // the disconnect so they do not have to ask the service about a tap that never reached it.
        let cancelled: Vec<_> = self
            .pending
            .iter()
            .filter_map(|(number, pending)| {
                let Kind::Tap {
                    computer,
                    session,
                    started: false,
                    ..
                } = pending.kind
                else {
                    return None;
                };
                (!self.has_session(computer, session)).then_some(*number)
            })
            .collect();
        for number in cancelled {
            if let Some(pending) = self.pending.remove(&number) {
                self.hand_in(
                    &pending.fonso,
                    Heard::Answer {
                        number: pending.local,
                        answer: Err(Lost::NotSent),
                    },
                    now,
                    out,
                );
            }
        }

        let sessions: BTreeMap<_, _> = self
            .catalog
            .computers()
            .iter()
            .filter_map(|it| Some((it.facts.key.clone(), it.session?)))
            .collect();
        let computers: Vec<_> = self
            .catalog
            .computers()
            .iter()
            .map(|it| it.facts.clone())
            .collect();
        let ids: Vec<_> = self.visits.keys().cloned().collect();
        for id in ids {
            self.sync_visit(&id, &computers, &sessions, returned, facts, now, out);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn sync_visit(
        &mut self,
        id: &FonsoId,
        computers: &[rules::Computer],
        sessions: &BTreeMap<String, Session>,
        returned: bool,
        facts: &Facts,
        now: Now,
        out: &mut Orders,
    ) {
        let Some(mut visit) = self.visits.remove(id) else {
            return;
        };
        let home = facts
            .fonso(id)
            .and_then(|it| self.catalog.name(it.on?))
            .map(str::to_owned);
        if visit.home != home {
            visit.home.clone_from(&home);
            self.tells(id, &mut visit, Heard::Home(home), now, out);
        }
        if visit.names != self.names {
            visit.names.clone_from(&self.names);
            if let Some(named) = self.names.iter().find(|it| it.id == id.as_str()) {
                visit.name.clone_from(named);
            }
            let agents = self.names.clone();
            self.tells(id, &mut visit, Heard::Named { agents }, now, out);
        }

        let was_known = !visit.computers.is_empty();
        let new_session = sessions
            .iter()
            .any(|(key, session)| visit.sessions.get(key) != Some(session));
        let replaced = |key: &str| {
            visit
                .sessions
                .get(key)
                .zip(sessions.get(key))
                .is_some_and(|(old, new)| old != new)
        };
        if computers.iter().any(|c| replaced(&c.key)) {
            // Catalogs can be identical on either side of a reconnect, but a review is not.
            // Let the rules see the old connection end before presenting the new one.
            let offline = computers
                .iter()
                .cloned()
                .map(|mut c| {
                    if replaced(&c.key) {
                        c.answers = false;
                        c.signs_in = false;
                    }
                    c
                })
                .collect();
            self.tells(id, &mut visit, Heard::Computers(offline), now, out);
            visit.computers.clear();
            visit.standing = None;
        }
        visit
            .reviews
            .retain(|computer, session| self.has_session(*computer, *session));
        visit.sessions.clone_from(sessions);
        if visit.computers != computers {
            visit.computers = computers.to_vec();
            self.tells(
                id,
                &mut visit,
                Heard::Computers(computers.to_vec()),
                now,
                out,
            );
        }
        if returned || (new_session && was_known) {
            self.tells(id, &mut visit, Heard::Online, now, out);
        }
        self.standing(id, &mut visit, facts, now, out);
        self.visits.insert(id.clone(), visit);
    }

    fn standing(
        &mut self,
        id: &FonsoId,
        visit: &mut Visit,
        facts: &Facts,
        now: Now,
        out: &mut Orders,
    ) {
        let target = visit
            .mail
            .asks()
            .and_then(|target| self.catalog.get(target));
        let standing = target.map(|it| {
            let standing = facts
                .approval_keys
                .get(&it.key)
                .map_or(Standing::NotKnown, |it| it.standing);
            (it.facts.key.clone(), standing)
        });
        let front = target.map(|it| it.key.clone());
        if visit.standing != standing {
            visit.standing.clone_from(&standing);
            if let Some((computer, standing)) = standing {
                self.tells(id, visit, Heard::Standing { computer, standing }, now, out);
            }
        }
        if let Some((number, MailPlace::Page)) = self.visit(id)
            && visit.approval_front != front
        {
            visit.approval_front.clone_from(&front);
            out.push(Order::ApprovalKeyFront(
                number,
                front.map(|key| (key, approval_standing::Front::Computer)),
            ));
        }
    }

    fn has_session(&self, computer: ComputerId, session: Session) -> bool {
        self.catalog
            .computers()
            .iter()
            .any(|it| it.id == computer && it.session == Some(session))
    }

    fn opened(
        &mut self,
        number: PageNumber,
        open: OpenMail,
        facts: &Facts,
        now: Now,
        out: &mut Orders,
    ) {
        if let Some((old, _)) = &self.active {
            self.closed(*old, now, out);
        }
        let id = open.fonso.clone();
        let place = open.place;
        self.active = Some((number, open));
        let visit = self.visits.entry(id.clone()).or_insert_with(|| {
            out.push(Order::Find(saved(&id)));
            Visit::new(&id, facts)
        });
        visit.rests_until = None;
        visit.drawn = None;
        self.sync(facts, now, out);
        if place == MailPlace::Page {
            self.hand_in(&id, Heard::Opened, now, out);
        }
    }

    fn closed(&mut self, number: PageNumber, now: Now, out: &mut Orders) {
        let Some((_, open)) = self.active.take_if(|(at, _)| *at == number) else {
            return;
        };
        if open.place == MailPlace::Page {
            self.hand_in(&open.fonso, Heard::Closed, now, out);
        }
        self.controls.clear();
        if let Some(visit) = self.visits.get_mut(&open.fonso) {
            visit.rests_until = Some(now.steady.saturating_add(LINGER));
            visit.approval_front = None;
            visit.effect = None;
            visit.help = false;
            visit.drawn = None;
            visit.last_page = None;
            visit.was_changing = visit.mail.is_changing();
        }
    }

    fn input(&mut self, page: PageNumber, input: OnMail, now: Now, out: &mut Orders) {
        let Some((_, open)) = self
            .active
            .as_ref()
            .filter(|(at, open)| *at == page && open.place == MailPlace::Page)
        else {
            return;
        };
        let id = open.fonso.clone();
        if let OnMail::Handled(number) = input {
            if let Some(visit) = self.visits.get_mut(&id) {
                visit.effect.take_if(|(at, _)| *at == number);
            }
            return;
        }
        let Some(event) = self.controls.event(input) else {
            return;
        };
        if let Heard::Pressed(key) = &event
            && let Some(visit) = self.visits.get_mut(&id)
            && visit.mail.page().is_some_and(|page| {
                page.buttons().into_iter().any(|button| {
                    use rules::page::Press::{
                        Assign, Checked, LimitAndAssign, Move, Save, Unassign,
                    };
                    button.key == *key
                        && button.works
                        && !button.waits
                        && matches!(
                            button.press,
                            Assign | Checked | LimitAndAssign | Move | Save | Unassign
                        )
                })
            })
        {
            visit.until = Some(now.steady.saturating_add(PATIENCE));
        }
        self.hand_in(&id, event, now, out);
    }

    fn done(&mut self, number: Number, result: Result<Vec<u8>, Lost>, now: Now, out: &mut Orders) {
        let Some(pending) = self.pending.remove(&number) else {
            return;
        };
        if let Kind::Ask {
            review: Some((computer, session)),
        } = pending.kind
        {
            if !self.has_session(computer, session) {
                return;
            }
            if result.is_ok()
                && let Some(visit) = self.visits.get_mut(&pending.fonso)
            {
                visit.reviews.insert(computer, session);
            }
        }
        self.hand_in(
            &pending.fonso,
            Heard::Answer {
                number: pending.local,
                answer: result,
            },
            now,
            out,
        );
    }

    fn watch(&mut self, number: Number, ended: bool, now: Now, out: &mut Orders) {
        let Some(pending) = self
            .pending
            .get(&number)
            .filter(|pending| matches!(pending.kind, Kind::Watch))
        else {
            return;
        };
        let id = pending.fonso.clone();
        let local = pending.local;
        let watched = if ended {
            self.pending.remove(&number);
            Watched::Ended(local)
        } else {
            Watched::New(local)
        };
        self.hand_in(&id, Heard::Changed(watched), now, out);
    }

    fn found(&mut self, key: Key, value: phone_feature::Found, now: Now, out: &mut Orders) {
        let Some(id) = self.visits.keys().find(|id| saved(id) == key).cloned() else {
            return;
        };
        let Some(mut visit) = self.visits.remove(&id) else {
            return;
        };
        visit.pending_find = false;
        // A live read replaces the previous saved list, even if reading that list was slow.
        let kept = visit.pending_keep.take();
        let text = value
            .value()
            .and_then(|bytes| String::from_utf8(bytes).ok());
        self.tells(&id, &mut visit, Heard::Kept(text), now, out);
        if let Some(text) = kept {
            self.keep(&id, &mut visit, text, out);
        }
        self.visits.insert(id, visit);
    }

    fn prune_and_show(&mut self, facts: &Facts, now: Now, out: &mut Orders) {
        let active = self.active.as_ref().map(|(_, open)| &open.fonso);
        self.visits.retain(|id, visit| {
            active == Some(id)
                || visit.mail.is_changing()
                || (!visit.was_changing
                    && active.is_none()
                    && visit.rests_until.is_some_and(|until| now.steady < until))
        });
        self.pending.retain(|number, pending| {
            let stays = self.visits.contains_key(&pending.fonso);
            if !stays && !matches!(pending.kind, Kind::Tap { .. }) {
                out.push(Order::Forget(*number));
            }
            stays
        });
        let Some((number, open)) = self.active.clone() else {
            return;
        };
        let Some(mut visit) = self.visits.remove(&open.fonso) else {
            return;
        };
        self.standing(&open.fonso, &mut visit, facts, now, out);
        let page = visit.mail.page();
        let leaves = open.place == MailPlace::Page && page.is_none();
        if !leaves {
            if std::mem::take(&mut visit.help) {
                let words = rules::words::help(facts.language, &visit.name).into();
                self.effect(&mut visit, SideEffect::Help(words));
            }
            let row = visit.mail.row();
            let words_on = (facts.language, facts.time_changes);
            if visit.last_page != page
                || visit.words_on != Some(words_on)
                || visit
                    .drawn
                    .as_ref()
                    .is_none_or(|shown| shown.row != row || shown.effect != visit.effect)
            {
                visit.last_page.clone_from(&page);
                visit.words_on = Some(words_on);
                let shown =
                    self.controls
                        .draw(row, page, visit.effect.clone(), facts.language, now.real);
                visit.drawn = Some(shown.clone());
                out.push(Order::Shows(number, shown));
            }
        }
        self.visits.insert(open.fonso, visit);
    }
}

impl Feature for Mail {
    const NAME: &'static str = "mail";
    const CHANGES: &'static [(&'static str, &'static str)] = phone_mail::CHANGES;
    const KEEPS: usize = 0;
    // The addresses of all Fonsos whose Mail was opened, about 350 bytes each. They only save the first moment: one that finds no room is
    // read from a computer again.
    const LASTS: usize = 32 * 1_024;
    type Open = OpenMail;
    type Input = OnMail;
    type Page = MailPage;

    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(&mut self, event: Event<OpenMail, OnMail>, facts: &Arc<Facts>, now: Now) -> Orders {
        let mut out = Vec::new();
        if !matches!(event, Event::Opened(..))
            && self
                .last_facts
                .as_ref()
                .is_none_or(|last| !Arc::ptr_eq(last, facts))
        {
            self.sync(facts, now, &mut out);
        }
        self.last_facts = Some(facts.clone());
        match event {
            Event::Opened(number, open) => self.opened(number, open, facts, now, &mut out),
            Event::Closed(number) => self.closed(number, now, &mut out),
            Event::Input(number, input) => self.input(number, input, now, &mut out),
            Event::Answered(number, result) => {
                self.done(number, phone_mail::answer(result), now, &mut out)
            }
            Event::Tapped(number, result) => {
                self.done(number, phone_mail::tapped(result), now, &mut out)
            }
            Event::WatchStands(number) | Event::Frame(number, _) => {
                self.watch(number, false, now, &mut out)
            }
            Event::WatchEnded(number, _) => self.watch(number, true, now, &mut out),
            Event::Found(key, value) => self.found(key, value, now, &mut out),
            Event::Wakes => {
                let due: Vec<_> = self
                    .visits
                    .iter()
                    .filter(|(_, visit)| {
                        visit
                            .mail
                            .wakes_at()
                            .is_some_and(|at| at <= rule_time(now).steady)
                    })
                    .map(|(id, _)| id.clone())
                    .collect();
                for id in due {
                    self.hand_in(&id, Heard::Woke, now, &mut out);
                }
            }
            Event::Locked => {
                for visit in self.visits.values_mut() {
                    visit.until = None;
                }
                // Anything already handed to the driver still needs its eventual answer.
                for pending in self.pending.values_mut() {
                    if let Kind::Tap {
                        until,
                        started: false,
                        ..
                    } = &mut pending.kind
                    {
                        *until = now.steady;
                    }
                }
            }
            Event::Facts
            | Event::Signed(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Said(..)
            | Event::Fetched(..) => {}
        }
        self.prune_and_show(facts, now, &mut out);
        out
    }

    fn may_dispatch(&self, number: Number) -> bool {
        self.pending.get(&number).is_some_and(|pending| {
            matches!(pending.kind, Kind::Tap { computer, session, started: false, .. } if self.has_session(computer, session))
        })
    }

    fn begin_dispatch(&mut self, number: Number, now: Now) -> Dispatch {
        if !self.may_dispatch(number) {
            return Dispatch::Refuse;
        }
        let Some(Kind::Tap {
            session,
            until,
            started,
            ..
        }) = self
            .pending
            .get_mut(&number)
            .map(|pending| &mut pending.kind)
        else {
            return Dispatch::Refuse;
        };
        if now.steady >= *until {
            return Dispatch::Refuse;
        }
        *started = true;
        Dispatch::Only(*session)
    }

    fn wake_at(&self) -> Option<Millis> {
        self.visits
            .values()
            .filter_map(|visit| {
                let wake = visit.mail.wakes_at().and_then(|at| at.try_into().ok());
                let rest = visit.rests_until.filter(|_| !visit.mail.is_changing());
                wake.into_iter().chain(rest).min()
            })
            .min()
    }
}
