//! Joins [`phone_connections`] to the core: what the Fonsos may do with the connections of the plugins, and what was done with them.
//!
//! The list, a connection, its tools and its history are one page, because each lies over the one before and all live by the same
//! answers.
//!
//! **A change that the person has tapped still leaves when they close the page right behind the tap.** The rules read the list of the
//! computer before each change, to see whether it's still the same sign-in. So that one reading goes on without a page, and everything
//! else ends with it. See [`Connections::ends_what_nobody_needs`].
//!
//! **"Always allow" for all computers is signed here,** as a plugin is on the page of what a Fonso is made of. The rules say when, and the
//! core holds a signed call back at the last moment when [`Connections::may_dispatch`](Feature::may_dispatch) says that it doesn't count any
//! more. The call that brings a rule to the other computers leaves also when the page is closed, because the rule counts already.
//!
//! Whether a rule can be removed, only the page of the permissions knows, and only it asks and removes. The facts bring what it says.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_changes::PublishPermission;
use phone_connections::{
    AskId, Came, ChangeId, Computer, ConnectionKey, ConnectionPage, Connections as Rules,
    DraftPage, Edit, Effect, End, Event as Its, Fonso, Front, Here, HistoryItem, HistoryPage,
    ListPage, OnlyHere, Order as Does, Part, QuestionId, Removal, RuleRow, RuleSharing, RuleSheet,
    Seen, SheetComputer, SigningId, Stamp, ToolKey, ToolsPage, UseId, UsePage, UseRow, WatchEnd,
    WatchId, Who, phone_signed,
};
use phone_feature::causes::{KnownNames, Trouble};
use phone_feature::{
    Call, Change, ComputerId, ComputerKey, Event, Facts, Failure, Feature, FonsoId, GoTo,
    LONGEST_CHECK, Lane, Millis, NotHere, Now, Number, Numbers, Offer, Order, PageNumber, Patience,
    Portrait, PortraitSize, Random, Reach, Removable, Sentence, ServiceRules, Session, SignEnd,
    SigningHere, Tap, TapEnd, TapGrant, Whose,
};
use phone_wire::services::PLEXUS;
use serde_json::value::RawValue;

use crate::faces::FaceOf;

const LIST: &str = "connections.overview";
const WATCH: &str = "connections.watch";
const PREPARE: &str = "rules.prepare";

/// So long a question waits for a session, and for the word whether the computer offers it.
const WAITS: Millis = 30_000;

/// The code with which a computer refuses what it doesn't let a phone do. What it surely doesn't offer isn't asked, and ends with it, too.
const NOT_ADMITTED: &str = "not admitted";
/// How a service refuses what it doesn't know. The rules hear the same of a computer that surely doesn't offer to prepare a rule.
const NOT_OFFERED: &str = "unknown_method";

type Orders = Vec<Order<ConnectionsAt, ConnectionsPage>>;

/// A connection that the person opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenConnection {
    /// Which one.
    pub key: ConnectionKey,
    /// From the row that they have tapped. If another sign-in is there by now, the page says that the connection is gone. `None` when
    /// they haven't come from a row of the list.
    pub seen: Option<Seen>,
}

/// Where the person is. Each one but the list lies over those before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectionsAt {
    /// At the list of all connections.
    List,
    /// At this one.
    One(OpenConnection),
    /// At its tools.
    Tools(OpenConnection),
    /// At everything that was done with it.
    History(OpenConnection),
}

impl ConnectionsAt {
    fn one(&self) -> Option<&OpenConnection> {
        match self {
            Self::List => None,
            Self::One(one) | Self::Tools(one) | Self::History(one) => Some(one),
        }
    }

    fn one_mut(&mut self) -> Option<&mut OpenConnection> {
        match self {
            Self::List => None,
            Self::One(one) | Self::Tools(one) | Self::History(one) => Some(one),
        }
    }

    fn front(&self) -> Front {
        match self {
            Self::List => Front::List,
            Self::One(_) => Front::Connection,
            Self::Tools(_) => Front::Tools,
            Self::History(_) => Front::History,
        }
    }
}

/// What the person does on the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnConnections {
    /// They go to another place of the page, or back.
    Goes(ConnectionsAt),
    /// They pull the page, or tap "Try again".
    Pull,
    /// They choose another setting for an action.
    Set {
        /// [`SettingRow::action`](phone_connections::SettingRow::action).
        action: Arc<str>,
        /// [`SettingRow::stamp`](phone_connections::SettingRow::stamp).
        stamp: Stamp,
        /// What they have chosen.
        effect: Effect,
    },
    /// "Remove…" on a rule. The question opens on a sheet over the page.
    RemoveRule {
        /// [`RuleRow::id`].
        rule: Arc<str>,
        /// [`RuleRow::stamp`].
        stamp: Stamp,
    },
    /// "Ask for access" is switched.
    AskForAccess(bool),
    /// They open the approval that a Fonso has asked for: [`NeedsAccess::card`](phone_connections::NeedsAccess::card).
    OpenCard {
        /// Its id.
        card: Arc<str>,
    },
    /// "Add a rule". The draft is in the next page.
    StartRule,
    /// They change the draft. For the field after each letter.
    Draft(Edit),
    /// They add the rule of the draft, as it stands on the screen: [`DraftPage::stamp`].
    ///
    /// With "Always allow" the person may have to tap "Add" twice. When [`ConnectionsPage::only_here`] stands beside the button afterwards, nothing was added,
    /// and the next one adds the rule. When [`ConnectionsPage::rule_sheet`] is there, [`Signs`](Self::Signs) adds it.
    AddRule(Stamp),
    /// They close the draft. If it was sent already, it goes on. An "Always allow" that hasn't left yet is dropped.
    EndRule,
    /// "Allow" on the sheet with this id, and Android asks who they are. Nothing happens as long as [`ConnectionsPage::cannot_sign`] has a
    /// reason.
    Signs(QuestionId),
    /// They close the sheet with this id. Nothing was added, and the draft stays.
    ClosesSheet(QuestionId),
    /// A tool is chosen for the approval, or not any more.
    Choose(ToolKey, bool),
    /// "Approve", for [`Approve::stamp`](phone_connections::Approve::stamp).
    Approve(Stamp),
    /// A tool is switched off or on.
    SwitchTool(ToolKey, bool),
    /// They come near a place where more uses are, see [`HistoryItem::More`].
    MoreUses(Option<UseId>),
    /// "Try again" at a place of the history that leads in a circle.
    HistoryAnew,
    /// They tap a use, and it opens on a sheet.
    OpenUse(UseId),
    /// They close it.
    CloseUse,
}

/// All that the page shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionsPage {
    /// Where the person is.
    pub at: ConnectionsAt,
    /// The list.
    pub list: Arc<ListPage>,
    /// The connection that is open, everywhere but at the list.
    pub one: Option<Arc<ConnectionPage>>,
    /// What is in the way of the open connection.
    pub problem_explanation: Option<Box<Trouble>>,
    /// Why the last change was refused, when the computer sent a known cause in place of its prose or a general refusal.
    pub change_explanation: Option<Box<Trouble>>,
    /// Why the rule on the sheet could not be saved.
    pub draft_explanation: Option<Box<Trouble>>,
    /// Its tools, while the person is there.
    pub tools: Option<Arc<ToolsPage>>,
    /// Everything that was done with it, while they are there.
    pub history: Option<Arc<HistoryPage>>,
    /// The draft of a rule, on a sheet.
    pub draft: Option<Arc<DraftPage>>,
    /// Beside the button of the draft: the rule would count on this computer only. The person has tapped "Add" once, and nothing was added.
    pub only_here: Option<OnlyHere>,
    /// The sheet that lies over the draft when the rule can count on all computers. The same one as for "Confirm…" on the page of the
    /// permissions.
    pub rule_sheet: Option<Arc<RuleSheet>>,
    /// Why this phone can't sign at the moment what stands on that sheet. Then the sheet has no button. `None` when it can, and without a
    /// sheet.
    pub cannot_sign: Option<NotHere>,
    /// How far the last "Always allow" for all computers is on its way. It stays when the draft has closed.
    pub sharing: Option<RuleSharing>,
    /// A use whole, on a sheet.
    pub one_use: Option<Arc<UsePage>>,
    /// The [change](ConnectionPage::change) that the person has made last still goes on.
    pub is_changing: bool,
    /// It's the rule of the draft that is being added. What stands in the draft can't be changed meanwhile.
    pub is_adding: bool,
    /// The faces of all Fonsos that the page names, in the size of a row, each once.
    pub faces: Arc<[FaceOf]>,
}

/// What a number of ours stands for. The ids are the crate's own.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ordered {
    /// The first question that this reading is for.
    Reading(AskId),
    Change(ChangeId),
    /// A rule that counts already goes to the other computers.
    Publish(ChangeId),
    Sign(SigningId),
    Watch(WatchId),
}

/// Something that is read from a computer.
#[derive(Debug)]
struct Reading {
    /// The questions of the rules that it answers. Those that wait for the same thing go together.
    ids: Vec<AskId>,
    computer: ComputerKey,
    call: Call,
    /// A change waits for it.
    is_for_a_change: bool,
    /// It's given up at this moment if it still waits for a session. **For a change also when it was asked long ago:** nobody expects any
    /// more that a tap from half a minute ago still leaves.
    until: Millis,
    /// In which session it was asked, and when. `None` while it waits.
    asked: Option<(Session, Millis)>,
}

/// What the rules were told of a computer last, and what they needn't know of it.
#[derive(Clone, Debug, PartialEq)]
struct Told {
    id: ComputerId,
    computer: Computer,
    /// The session, and whether the list and its watch are offered in it.
    here: Option<(Session, bool, bool)>,
}

/// The rules, and what they needn't know: numbers, sessions, pictures and the number of the page.
#[derive(Debug)]
pub struct Connections {
    pub(crate) rules: Rules,
    numbers: Numbers<Ordered>,
    readings: Vec<Reading>,
    patience: BTreeMap<(ComputerKey, &'static str), Patience>,
    /// When a signed rule goes once more to a service that had to refuse it for a moment.
    waited_at: Option<Millis>,
    page: Option<PageNumber>,
    at: ConnectionsAt,
    /// The use that lies open.
    one_use: Option<UseId>,
    /// The part of the page that the rules know to be in front.
    front: Option<Front>,
    /// The last facts that were looked at. Below them is what the rules were told out of them.
    facts: Option<Arc<Facts>>,
    told: Vec<Told>,
    fonsos: Vec<Fonso>,
    service_rules: Option<Arc<ServiceRules>>,
    /// The computer whose rules this page has asked for.
    wants_rules_of: Option<ComputerKey>,
    portraits: Vec<Portrait>,
    shown: Option<ConnectionsPage>,
}

pub(crate) type OverviewEvent = Event<ConnectionsAt, OnConnections>;

fn told_of(its: &phone_feature::Computer) -> Told {
    let is_offered = |operation| its.offers.of(PLEXUS, operation) == Offer::Yes;
    Told {
        id: its.id,
        computer: Computer {
            key: its.key.clone(),
            name: its.name.name.clone(),
        },
        here: (its.session).map(|session| (session, is_offered(LIST), is_offered(WATCH))),
    }
}

/// A Fonso without a name isn't told. Its rows say that nobody knows one, and no new rule can be made for it.
fn fonsos_of(facts: &Facts) -> Vec<Fonso> {
    let fonso = |its: &phone_feature::Fonso| {
        let on = its.on.and_then(|on| facts.computer(on));
        Some(Fonso {
            id: its.id.clone(),
            name: its.name.clone()?,
            on: on.map(|on| on.key.clone()),
        })
    };
    facts.fonsos.iter().filter_map(fonso).collect()
}

fn removal(its: Removable) -> Removal {
    match its {
        Removable::NotOffered => Removal::NotOffered,
        Removable::Offered { asks_the_person } => Removal::Offered { asks_the_person },
        Removable::Underway => Removal::Underway,
        Removable::Pending => Removal::Pending,
        Removable::Removed => Removal::Removed,
    }
}

/// Whether a computer without a session may have one within seconds.
fn may_come(reach: Reach) -> bool {
    match reach {
        Reach::Answering | Reach::Connecting { .. } | Reach::Updating => true,
        Reach::Silent { .. }
        | Reach::Refused { .. }
        | Reach::NotPaired { .. }
        | Reach::TooOld { .. } => false,
    }
}

/// What becomes of a question that has no place at its computer yet.
enum Next {
    Asks(Session),
    Waits,
    Ends(Came<'static>),
}

impl Reading {
    fn next(&self, facts: &Facts, now: Now) -> Next {
        let Some(computer) = facts.computer_with_key(&self.computer) else {
            return Next::Ends(Came::NoAnswer);
        };
        let is_over = self.until <= now.steady;
        let offer = (computer.offers).of(self.call.service, self.call.operation);
        match (computer.session, offer) {
            (Some(session), Offer::Yes) => Next::Asks(session),
            (Some(_), Offer::No) if self.call.operation == PREPARE => {
                Next::Ends(Came::Refused(NOT_OFFERED))
            }
            (Some(_), Offer::No) => Next::Ends(Came::Refused(NOT_ADMITTED)),
            // Its services are still starting. One that never says what it offers is asked all the same.
            (Some(session), Offer::NotKnownYet) if is_over => Next::Asks(session),
            (Some(_), Offer::NotKnownYet) => Next::Waits,
            (None, _) if is_over || !may_come(computer.reach) => Next::Ends(Came::NoAnswer),
            (None, _) => Next::Waits,
        }
    }
}

/// Everybody whom a rule names, also the one that keeps it from counting.
fn in_rule(rule: &RuleRow) -> Vec<&Who> {
    let other = rule.stopped_by.as_ref().and_then(|its| its.rule.as_ref());
    std::iter::once(&rule.who)
        .chain(other.map(|other| &other.who))
        .collect()
}

/// Everybody whom the page names, each once: first the sheets, which lie on top, then what is below them from the top down.
fn named_on(page: &ConnectionsPage) -> Vec<FonsoId> {
    let one_use = page.one_use.iter().map(|its| &its.row);
    let its_rules = page.one_use.iter().flat_map(|its| {
        let targets = its.targets.iter().filter_map(|to| to.by_rule.as_ref());
        targets.chain(&its.by_rule)
    });
    let its_rules = its_rules.filter_map(|by| by.now.as_deref());
    let draft = page.draft.iter().flat_map(|its| {
        let chosen = its.who.iter().chain(its.rule.iter().map(|rule| &rule.who));
        chosen.chain(&its.who_choices)
    });
    let history = page.history.iter().flat_map(|its| &its.items);
    let history = history.filter_map(|item| match item {
        HistoryItem::Use(one) => Some(one),
        HistoryItem::More { .. } => None,
    });
    let one = page.one.iter();
    let policies = one.clone().filter_map(|its| match &its.policies {
        Part::Is(policies) => Some(policies),
        Part::Reading | Part::CantRead => None,
    });
    let rules = policies.flat_map(|its| &its.rules);
    let of_use = |one: &'_ UseRow| -> Option<FonsoId> { id_of(&one.who).cloned() };
    let of_rule = |rule: &RuleRow| -> Vec<FonsoId> {
        let all = in_rule(rule).into_iter();
        all.filter_map(id_of).cloned().collect()
    };
    let all = (one_use.filter_map(of_use))
        .chain(its_rules.flat_map(of_rule))
        .chain(draft.filter_map(id_of).cloned())
        .chain(history.filter_map(of_use))
        .chain(rules.flat_map(of_rule))
        .chain(one.flat_map(|its| &its.uses).filter_map(of_use));
    let mut known = BTreeSet::new();
    all.filter(|fonso| known.insert(fonso.clone())).collect()
}

fn id_of(who: &Who) -> Option<&FonsoId> {
    match who {
        Who::Fonso { id, .. } => Some(id),
        Who::AnyFonso | Who::Module | Who::OtherComputer { .. } | Who::Unknown => None,
    }
}

fn portrait(fonso: &FonsoId) -> Portrait {
    Portrait {
        of: Whose::Fonso(fonso.clone()),
        size: PortraitSize::Row,
    }
}

impl Connections {
    pub(crate) fn new_reader() -> Self {
        Self {
            rules: Rules::new(),
            numbers: Numbers::default(),
            readings: Vec::new(),
            patience: BTreeMap::new(),
            waited_at: None,
            page: None,
            at: ConnectionsAt::List,
            one_use: None,
            front: None,
            facts: None,
            told: Vec::new(),
            fonsos: Vec::new(),
            service_rules: None,
            wants_rules_of: None,
            portraits: Vec::new(),
            shown: None,
        }
    }

    pub(crate) fn offers_overview(computer: &phone_feature::Computer) -> bool {
        computer.offers.of(PLEXUS, LIST) != Offer::No
    }

    // From the rules to the core

    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its<'_>, facts: &Facts, now: Now, orders: &mut Orders) {
        for its in self.rules.handle(event) {
            match its {
                Does::Ask(ask) | Does::Prepare(ask) => {
                    let call = Call {
                        service: ask.service,
                        operation: ask.operation,
                        params: ask.params,
                    };
                    let until = now.steady.saturating_add(WAITS);
                    self.waits_for(ask.id, ask.computer, call, ask.is_for_a_change, until);
                }
                Does::Forget(id) => {
                    let is_it = |its: &mut Reading| its.ids.contains(&id);
                    for reading in self.readings.extract_if(.., is_it).collect::<Vec<_>>() {
                        let number = self.numbers.take_its(&Ordered::Reading(reading.ids[0]));
                        orders.extend(number.map(Order::Forget));
                    }
                }
                Does::Sign(id, bytes) => orders.push(Order::Sign {
                    number: self.numbers.give(Ordered::Sign(id)),
                    bytes: bytes.0,
                    sentence: Sentence::ConfirmsPermission,
                }),
                Does::SignByTap {
                    id,
                    computer,
                    session,
                    grant,
                } => {
                    let its = facts.computer_with_key(&computer).filter(|its| {
                        its.session == Some(session)
                            && matches!(its.signing, SigningHere::Ready(_))
                            && its.tap_key.is_some()
                    });
                    if let Some(its) = its {
                        orders.push(Order::SignByTap {
                            number: self.numbers.give(Ordered::Sign(id)),
                            computer: its.id,
                            session,
                            grant: TapGrant::new(grant.0),
                        });
                    } else {
                        self.tells(
                            Its::Signed(id, phone_connections::SignEnd::NotPossible),
                            facts,
                            now,
                            orders,
                        );
                    }
                }
                Does::EndSign(id) => {
                    let number = self.numbers.take_its(&Ordered::Sign(id));
                    orders.extend(number.map(Order::Forget));
                }
                Does::Wait(span) => self.waited_at = Some(now.steady.saturating_add(span)),
                Does::Publish(publish) => self.publishes(publish, facts, now, orders),
                Does::Change(call) => self.taps(call, facts, now, orders),
                Does::Remove {
                    computer,
                    module,
                    rule,
                } => orders.push(Order::GoTo(GoTo::Removal {
                    computer,
                    module: module.into(),
                    id: rule,
                })),
                Does::OpenCard { computer, card } => {
                    orders.push(Order::GoTo(GoTo::Approval { computer, card }));
                }
                Does::Watch {
                    id,
                    computer,
                    service,
                    operation,
                    params,
                } => {
                    let its = facts.computer_with_key(&computer);
                    let is_refused =
                        its.is_some_and(|its| its.offers.of(service, operation) == Offer::No);
                    match its.and_then(|its| its.session) {
                        Some(session) if !is_refused => orders.push(Order::Watch {
                            number: self.numbers.give(Ordered::Watch(id)),
                            session,
                            call: Call {
                                service,
                                operation,
                                params,
                            },
                        }),
                        here => {
                            let end = match here {
                                Some(_) => WatchEnd::Refused,
                                None => WatchEnd::Lost,
                            };
                            self.tells(Its::WatchEnded(id, end), facts, now, orders);
                        }
                    }
                }
                Does::Unwatch(id) => {
                    let number = self.numbers.take_its(&Ordered::Watch(id));
                    orders.extend(number.map(Order::Forget));
                }
                Does::Record {
                    operation,
                    unexpected,
                    ..
                } => orders.push(Order::Note(format!("{operation}: {unexpected}"))),
            }
        }
    }

    /// The rules want something read. What waits for the same already takes this along: it's asked later than both.
    fn waits_for(
        &mut self,
        id: AskId,
        computer: ComputerKey,
        call: Call,
        is_for_a_change: bool,
        until: Millis,
    ) {
        let is_same = |its: &&mut Reading| {
            its.asked.is_none() && its.computer == computer && its.call == call
        };
        if let Some(waiting) = self.readings.iter_mut().find(is_same) {
            waiting.ids.push(id);
            waiting.is_for_a_change |= is_for_a_change;
            return;
        }
        self.readings.push(Reading {
            ids: vec![id],
            computer,
            call,
            is_for_a_change,
            until,
            asked: None,
        });
    }

    fn taps(
        &mut self,
        call: phone_connections::Call,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        let Some(computer) = facts.computer_with_key(&call.computer) else {
            return self.tells(Its::Ended(call.id, End::NotSent), facts, now, orders);
        };
        orders.push(Order::Tap(Tap {
            number: self.numbers.give(Ordered::Change(call.id)),
            computer: computer.id,
            change: Change::Call {
                expects: &[],
                // Only those of one connection wait for each other. One that asks the person can take minutes.
                lane: Lane::InTurn(format!("connection {}", call.connection)),
                check: call.may_ask_the_person.then_some(LONGEST_CHECK),
                call: Call {
                    service: call.service,
                    operation: call.operation.name(),
                    params: call.params,
                },
            },
            until: call.until,
        }));
    }

    fn publishes(
        &mut self,
        publish: phone_connections::Publish,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        let Some(computer) = facts.computer_with_key(&publish.computer) else {
            return self.tells(Its::Published(publish.id, End::NotSent), facts, now, orders);
        };
        let Ok(params) = RawValue::from_string(publish.params) else {
            return self.tells(Its::Published(publish.id, End::NotSent), facts, now, orders);
        };
        orders.push(Order::Tap(Tap {
            number: self.numbers.give(Ordered::Publish(publish.id)),
            computer: computer.id,
            change: Change::Known(Box::new(phone_changes::Tap::PublishPermission(
                PublishPermission {
                    params: params.into(),
                },
            ))),
            until: Some(publish.until),
        }));
    }

    /// Tells the rules how a question has ended that had no answer.
    fn has_ended(
        &mut self,
        id: AskId,
        operation: &str,
        came: Came<'_>,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        let event = match came {
            came if operation != PREPARE => Its::Heard(id, came),
            Came::Answer(body) => Its::Prepared(id, End::Answer(body)),
            Came::Refused(code) => Its::Prepared(
                id,
                End::Refused {
                    code,
                    detail: None,
                    message: None,
                },
            ),
            Came::NoAnswer => Its::Prepared(id, End::NotSent),
        };
        self.tells(event, facts, now, orders);
    }

    /// What this phone knows about the computer of the open connection, for a signature. All names come from this phone.
    fn knows_the_computer(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        let one = self.at.one();
        let Some(computer) = one.and_then(|one| facts.computer_with_key(&one.key.computer)) else {
            return;
        };
        let own_names = facts.computers.iter().filter_map(|its| {
            Some(phone_signed::OwnName {
                machine_id: its.machine.as_deref()?.to_owned(),
                name: its.name.name.to_string(),
            })
        });
        let own_fonsos = facts.fonsos.iter().filter_map(|its| {
            Some(phone_signed::OwnFonso {
                agent_id: its.id.as_str().to_owned(),
                name: its.name_at_home.as_deref()?.to_owned(),
            })
        });
        let this = computer.machine.as_deref().map(str::to_owned);
        let here = Here {
            computer: Arc::new(SheetComputer {
                key: computer.key.clone(),
                name: computer.name.name.clone(),
                mark: computer.name.mark.clone(),
            }),
            session: computer.session,
            prepares: computer.offers.of(PLEXUS, PREPARE) != Offer::No,
            place: phone_signed::Place {
                this_computer: this.map_or(
                    phone_signed::ThisComputer::NotKnown,
                    phone_signed::ThisComputer::Known,
                ),
                // Nothing here is for a vault.
                this_vault: None,
                own_names: own_names.collect(),
                own_fonsos: own_fonsos.collect(),
            },
            signer: match &computer.signing {
                SigningHere::Ready(signer) => Some(signer.key.clone()),
                SigningHere::Not(_) => None,
            },
            tap_key: computer.tap_key.clone().map(Box::new),
            ahead: computer.clock_ahead,
        };
        self.tells(Its::Here(here), facts, now, orders);
    }

    fn cannot_sign(&self, facts: &Facts) -> Option<NotHere> {
        self.rules.rule_sheet()?;
        let one = self.at.one()?;
        match facts
            .computer_with_key(&one.key.computer)
            .map(|its| &its.signing)
        {
            Some(SigningHere::Ready(_)) => None,
            Some(SigningHere::Not(why)) => Some(why.clone()),
            None => Some(NotHere::Preparing),
        }
    }

    /// Asks everything that can be asked now, and ends what nobody will answer.
    fn asks_what_waits(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        loop {
            let mut ended = None;
            for (at, reading) in self.readings.iter_mut().enumerate() {
                if reading.is_for_a_change && reading.until <= now.steady {
                    ended = Some((at, Came::NoAnswer));
                    break;
                }
                if reading.asked.is_some() {
                    continue;
                }
                match reading.next(facts, now) {
                    Next::Waits => {}
                    Next::Asks(session) => {
                        reading.asked = Some((session, now.steady));
                        let kind = (reading.computer.clone(), reading.call.operation);
                        orders.push(Order::Ask {
                            number: self.numbers.give(Ordered::Reading(reading.ids[0])),
                            session,
                            call: reading.call.clone(),
                            patience: self.patience.entry(kind).or_default().millis(),
                        });
                    }
                    Next::Ends(came) => {
                        ended = Some((at, came));
                        break;
                    }
                }
            }
            // What the rules hear can make them ask for something else.
            let Some((at, came)) = ended else {
                return;
            };
            let reading = self.readings.remove(at);
            let number = self.numbers.take_its(&Ordered::Reading(reading.ids[0]));
            orders.extend(number.map(Order::Forget));
            for id in reading.ids {
                self.has_ended(id, reading.call.operation, came, facts, now, orders);
            }
        }
    }

    // What has happened

    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Arc<Facts>, now: Now, orders: &mut Orders) {
        if (self.facts.as_ref()).is_some_and(|known| Arc::ptr_eq(known, facts)) {
            return;
        }
        self.facts = Some(facts.clone());
        self.waits_again(facts, now, orders);
        let told: Vec<Told> = facts.computers.iter().map(told_of).collect();
        let before = std::mem::replace(&mut self.told, told.clone());
        self.tells_the_computers(&before, &told, facts, now, orders);
        self.knows_the_computer(facts, now, orders);
        let fonsos = fonsos_of(facts);
        if fonsos != self.fonsos {
            self.fonsos.clone_from(&fonsos);
            self.tells(Its::Fonsos(fonsos), facts, now, orders);
        }
        if let Some(rules) = &facts.service_rules
            && self.service_rules.as_ref() != Some(rules)
        {
            self.service_rules = Some(rules.clone());
            let all = rules.rules.iter();
            let all = all.map(|(id, its)| (id.clone(), removal(*its)));
            let event = Its::Removals(rules.computer.clone(), all.collect());
            self.tells(event, facts, now, orders);
        }
        for its in &told {
            let known = before.iter().find(|before| before.id == its.id);
            if known.is_none_or(|known| known.here != its.here) {
                // Also when a session has only ended. The rules read once more then, and hear after a while that nobody answers. Without
                // that, a page that isn't watched would go on showing what may not be so any more.
                let event = Its::NewSession(its.computer.key.clone());
                self.tells(event, facts, now, orders);
            }
        }
    }

    /// What was asked in a session that is over waits for the next one, like something that was never asked.
    fn waits_again(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        let is_over = |reading: &mut Reading| {
            let its = facts.computer_with_key(&reading.computer);
            let session = its.and_then(|its| its.session);
            (reading.asked).is_some_and(|(asked, _)| session != Some(asked))
        };
        for reading in self.readings.extract_if(.., is_over).collect::<Vec<_>>() {
            let number = self.numbers.take_its(&Ordered::Reading(reading.ids[0]));
            orders.extend(number.map(Order::Forget));
            let is_for_a_change = reading.is_for_a_change;
            let until = match is_for_a_change {
                true => reading.until,
                false => now.steady.saturating_add(WAITS),
            };
            for id in reading.ids {
                let (computer, call) = (reading.computer.clone(), reading.call.clone());
                self.waits_for(id, computer, call, is_for_a_change, until);
            }
        }
    }

    fn tells_the_computers(
        &mut self,
        before: &[Told],
        told: &[Told],
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        let plain = |all: &[Told]| {
            all.iter()
                .map(|its| its.computer.clone())
                .collect::<Vec<_>>()
        };
        let stays = |its: &&Told| told.iter().any(|one| one.id == its.id);
        let mut known = plain(before);
        if !before.iter().all(|its| stays(&its)) {
            // One that is paired anew is another one, and what the rules know of the old one goes first.
            let stay: Vec<Told> = before.iter().filter(stays).cloned().collect();
            known = plain(&stay);
            self.tells(Its::Computers(known.clone()), facts, now, orders);
            self.service_rules = None;
            let is_paired = |key: &ComputerKey| facts.computer_with_key(key).is_some();
            self.patience.retain(|(key, _), _| is_paired(key));
        }
        if known != plain(told) {
            self.tells(Its::Computers(plain(told)), facts, now, orders);
        }
    }

    /// Says which part of the page the person sees, if that has changed. When they come back to it, the rules read it again.
    fn looks_at_the_front(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        let is_seen = self.page.is_some_and(|page| facts.is_seen(page));
        let front = is_seen.then(|| self.at.front());
        if front != self.front {
            self.front = front;
            self.tells(Its::Front(front), facts, now, orders);
        }
    }

    /// Asks the core for the rules of the computer whose connection is open, and says when none is any more.
    fn asks_for_the_rules(&mut self, orders: &mut Orders) {
        let Some(page) = self.page else { return };
        let computer = self.at.one().map(|one| &one.key.computer);
        if self.wants_rules_of.as_ref() != computer {
            self.wants_rules_of = computer.cloned();
            orders.push(Order::ServiceRules(page, self.wants_rules_of.clone()));
        }
    }

    /// The person goes to this place, or the page opens there.
    fn goes(&mut self, mut at: ConnectionsAt, facts: &Facts, now: Now, orders: &mut Orders) {
        // Within one connection a screen needn't repeat which row was tapped. The page still says it, for the next start of the app.
        if let (Some(before), Some(new)) = (self.at.one(), at.one_mut())
            && before.key == new.key
        {
            new.seen = new.seen.or(before.seen);
        }
        let is_same = self.at.one() == at.one();
        self.at = at;
        self.one_use = None;
        if !is_same {
            let event = match self.at.one().cloned() {
                Some(OpenConnection { key, seen }) => Its::Open { key, seen },
                None => Its::Close,
            };
            // The rules open or close it, and only then it comes to the front.
            self.front = None;
            self.tells(event, facts, now, orders);
            self.knows_the_computer(facts, now, orders);
            self.ends_what_nobody_needs(false, facts, now, orders);
        }
        self.looks_at_the_front(facts, now, orders);
    }

    /// Ends the readings of a connection that was left, and with the page also those of the lists. **Only a list stays that a change
    /// waits for:** the person has tapped, and it leaves when that list has come.
    fn ends_what_nobody_needs(
        &mut self,
        with_the_lists: bool,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        let is_needed = |its: &Reading| {
            let is_list = its.call.operation == LIST;
            its.is_for_a_change || is_list && !with_the_lists
        };
        let ends = self.readings.extract_if(.., |its| !is_needed(its));
        for reading in ends.collect::<Vec<_>>() {
            let number = self.numbers.take_its(&Ordered::Reading(reading.ids[0]));
            orders.extend(number.map(Order::Forget));
            if reading.call.operation == LIST {
                // The rules aren't told. They would call the computer silent, and the page would begin with that the next time.
                continue;
            }
            for id in reading.ids {
                let operation = reading.call.operation;
                self.has_ended(id, operation, Came::NoAnswer, facts, now, orders);
            }
        }
    }

    fn closes(&mut self, facts: &Facts, now: Now, orders: &mut Orders) {
        (self.page, self.wants_rules_of) = (None, None);
        self.looks_at_the_front(facts, now, orders);
        self.at = ConnectionsAt::List;
        self.one_use = None;
        self.tells(Its::Close, facts, now, orders);
        self.ends_what_nobody_needs(true, facts, now, orders);
    }

    fn does(&mut self, input: OnConnections, facts: &Facts, now: Now, orders: &mut Orders) {
        use OnConnections as On;
        let its = match input {
            On::Goes(at) => return self.goes(at, facts, now, orders),
            On::OpenUse(id) => return self.one_use = Some(id),
            On::CloseUse => return self.one_use = None,
            On::Pull => Its::Pull,
            On::Set {
                action,
                stamp,
                effect,
            } => Its::Set {
                action,
                stamp,
                effect,
            },
            On::RemoveRule { rule, stamp } => Its::RemoveRule { rule, stamp },
            On::AskForAccess(on) => Its::AskForAccess(on),
            On::OpenCard { card } => Its::OpenCard(card),
            On::StartRule => Its::StartRule,
            On::Draft(edit) => Its::Draft(edit),
            On::AddRule(stamp) => Its::AddRule(stamp),
            On::EndRule => Its::EndRule,
            On::Signs(sheet) => Its::Signs(sheet),
            On::ClosesSheet(sheet) => Its::ClosesSheet(sheet),
            On::Choose(tool, is_chosen) => Its::Choose(tool, is_chosen),
            On::Approve(stamp) => Its::Approve(stamp),
            On::SwitchTool(tool, on) => Its::SwitchTool(tool, on),
            On::MoreUses(after) => Its::MoreUses(after),
            On::HistoryAnew => Its::HistoryAnew,
        };
        self.tells(its, facts, now, orders);
    }

    fn hears_an_answer(
        &mut self,
        id: AskId,
        result: &Result<Vec<u8>, Failure>,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        let Some(at) = self.readings.iter().position(|its| its.ids[0] == id) else {
            return;
        };
        let reading = self.readings.remove(at);
        let kind = (reading.computer.clone(), reading.call.operation);
        let patience = self.patience.entry(kind).or_default();
        let asked = reading.asked.map_or(now.steady, |(_, at)| at);
        let came = match result {
            Ok(body) => Came::Answer(body),
            Err(Failure::Refused { code, .. }) => Came::Refused(code),
            Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {
                Came::NoAnswer
            }
        };
        match result {
            Ok(_) | Err(Failure::Refused { .. }) => patience.learn(asked, now.steady),
            Err(Failure::TooSlow) => patience.was_too_short(),
            Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {}
        }
        // The oldest first. Of two answers, the rules take the one that was asked for later.
        let mut ids = reading.ids.clone();
        ids.sort_unstable();
        for id in &ids {
            let event = match result {
                // Its refusals are those of the rule itself, and say as much.
                Err(Failure::Refused {
                    code,
                    detail,
                    message,
                }) if reading.call.operation == PREPARE => Its::Prepared(
                    *id,
                    End::Refused {
                        code,
                        detail: detail.as_deref(),
                        message: message.as_deref(),
                    },
                ),
                _ => {
                    self.has_ended(*id, reading.call.operation, came, facts, now, orders);
                    continue;
                }
            };
            self.tells(event, facts, now, orders);
        }
        // Whoever asked for the same before has heard something newer. An older question that is still out would only take a place.
        let is_old = |its: &mut Reading| {
            let is_same = its.computer == reading.computer && its.call == reading.call;
            is_same && its.ids.iter().max() < reading.ids.iter().max()
        };
        for old in self.readings.extract_if(.., is_old).collect::<Vec<_>>() {
            let number = self.numbers.take_its(&Ordered::Reading(old.ids[0]));
            orders.extend(number.map(Order::Forget));
            for id in old.ids {
                let operation = old.call.operation;
                self.has_ended(id, operation, Came::NoAnswer, facts, now, orders);
            }
        }
    }

    fn takes(
        &mut self,
        event: Event<ConnectionsAt, OnConnections>,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        match event {
            Event::Opened(page, at) => {
                (self.page, self.shown) = (Some(page), None);
                self.portraits.clear();
                self.goes(at, facts, now, orders);
            }
            Event::Input(_, input) => self.does(input, facts, now, orders),
            Event::Answered(number, result) => {
                if let Some(Ordered::Reading(id)) = self.numbers.take(number) {
                    self.hears_an_answer(id, &result, facts, now, orders);
                }
            }
            Event::Frame(number, body) => {
                if let Some(Ordered::Watch(id)) = self.numbers.get(number) {
                    let id = *id;
                    self.tells(Its::Notice(id, &body), facts, now, orders);
                }
            }
            Event::WatchEnded(number, result) => {
                self.a_watch_ends(number, &result, facts, now, orders)
            }
            Event::Tapped(number, end) => {
                let end = match &end {
                    TapEnd::Done(body) => End::Answer(body),
                    TapEnd::Refused {
                        code,
                        detail,
                        message,
                    } => End::Refused {
                        code,
                        detail: detail.as_deref(),
                        message: message.as_deref(),
                    },
                    TapEnd::NotSent | TapEnd::NotStored { .. } => End::NotSent,
                    TapEnd::MayHaveRun => End::NotKnown,
                };
                match self.numbers.take(number) {
                    Some(Ordered::Change(id)) => {
                        self.tells(Its::Ended(id, end), facts, now, orders);
                    }
                    Some(Ordered::Publish(id)) => {
                        self.tells(Its::Published(id, end), facts, now, orders);
                    }
                    _ => {}
                }
            }
            Event::Signed(number, end) => {
                if let Some(Ordered::Sign(id)) = self.numbers.take(number) {
                    let end = match &end {
                        SignEnd::Signature(signature) => {
                            phone_connections::SignEnd::Signature(signature)
                        }
                        SignEnd::Cancelled => phone_connections::SignEnd::NotVerified,
                        SignEnd::NotPossible(_) | SignEnd::KeyGone => {
                            phone_connections::SignEnd::NotPossible
                        }
                    };
                    self.tells(Its::Signed(id, end), facts, now, orders);
                }
            }
            Event::Locked => self.tells(Its::Locked, facts, now, orders),
            // The page is closed already, the rules have seen the facts, what has waited long enough is looked at behind this, and nothing
            // here is secret or needs a page of Android's own.
            Event::Closed(_)
            | Event::Facts
            | Event::Wakes
            | Event::WatchStands(_)
            | Event::Found(..)
            | Event::Checked(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Android(..)
            | Event::Said(..)
            | Event::Fetched(..) => {}
        }
    }

    fn a_watch_ends(
        &mut self,
        number: Number,
        result: &Result<(), Failure>,
        facts: &Facts,
        now: Now,
        orders: &mut Orders,
    ) {
        if let Some(Ordered::Watch(id)) = self.numbers.take(number) {
            let end = match result {
                Err(Failure::Refused { .. }) => WatchEnd::Refused,
                Ok(())
                | Err(Failure::TooSlow | Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {
                    WatchEnd::Lost
                }
            };
            self.tells(Its::WatchEnded(id, end), facts, now, orders);
        }
    }

    // The page

    /// Runs the reader without projecting a Connections page. A sign-in uses the list's visits, questions and watches.
    pub(crate) fn reads(&mut self, event: OverviewEvent, facts: &Arc<Facts>, now: Now) -> Orders {
        let mut orders = Vec::new();
        let (steady, real) = (now.steady, now.real);
        self.tells(Its::Now { steady, real }, facts, now, &mut orders);
        // Close before looking at facts, or a new session could start a reading nobody wants.
        if matches!(event, Event::Closed(_)) {
            self.closes(facts, now, &mut orders);
        }
        // Stop reading before taking new facts; when coming back, read after taking them.
        if !self.page.is_some_and(|page| facts.is_seen(page)) {
            self.looks_at_the_front(facts, now, &mut orders);
        }
        self.looks_around(facts, now, &mut orders);
        self.looks_at_the_front(facts, now, &mut orders);
        self.takes(event, facts, now, &mut orders);
        if self.waited_at.take_if(|at| *at <= steady).is_some() {
            self.tells(Its::Waited, facts, now, &mut orders);
        }
        self.asks_what_waits(facts, now, &mut orders);
        orders
    }

    /// The page goes behind everything else, whole, and only when it's another one.
    fn shows(&mut self, facts: &Facts, orders: &mut Orders) {
        let Some(number) = self.page else {
            return;
        };
        let one = self.rules.connection();
        let draft = self.rules.draft();
        let names = one
            .as_ref()
            .map(|one| KnownNames::new(facts, &one.key.computer));
        let view = names.as_ref().map(|names| names.view(PLEXUS));
        let problem_explanation = view
            .as_ref()
            .and_then(|view| self.rules.problem_explanation(view));
        let mut change_view = view;
        if let Some(view) = &mut change_view {
            view.changes = true;
        }
        let change_explanation = change_view
            .as_ref()
            .and_then(|view| self.rules.change_explanation(view, false));
        let draft_explanation = change_view
            .as_ref()
            .and_then(|view| self.rules.change_explanation(view, true));
        let is_open = |change: &phone_connections::ChangeState| change.is_open();
        let mut page = ConnectionsPage {
            at: self.at.clone(),
            list: Arc::new(self.rules.list(facts.language)),
            tools: (self.at.front() == Front::Tools)
                .then(|| self.rules.tools())
                .flatten()
                .map(Arc::new),
            history: (self.at.front() == Front::History)
                .then(|| self.rules.history())
                .flatten()
                .map(Arc::new),
            is_changing: (one.as_ref())
                .and_then(|one| one.change.as_ref())
                .is_some_and(|change| is_open(&change.state)),
            is_adding: (draft.as_ref())
                .and_then(|draft| draft.state.as_ref())
                .is_some_and(is_open),
            one: one.map(Arc::new),
            problem_explanation: problem_explanation.map(Box::new),
            change_explanation: change_explanation.map(Box::new),
            draft_explanation: draft_explanation.map(Box::new),
            draft: draft.map(Arc::new),
            only_here: self.rules.only_here(),
            rule_sheet: self.rules.rule_sheet().cloned().map(Arc::new),
            cannot_sign: self.cannot_sign(facts),
            sharing: self.rules.sharing().cloned(),
            one_use: (self.one_use)
                .and_then(|id| self.rules.one_use(id))
                .map(Arc::new),
            faces: Arc::new([]),
        };
        let fonsos = named_on(&page);
        let portraits: Vec<Portrait> = fonsos.iter().map(portrait).collect();
        let faces = fonsos.into_iter().zip(&portraits);
        let faces = faces.map(|(fonso, portrait)| FaceOf {
            fonso,
            face: facts.face(portrait),
        });
        page.faces = faces.collect();
        if self.portraits != portraits {
            self.portraits.clone_from(&portraits);
            orders.push(Order::Portraits(number, portraits));
        }
        if self.shown.as_ref() != Some(&page) {
            orders.push(Order::Shows(number, page.clone()));
            self.shown = Some(page);
        }
    }
}

impl Feature for Connections {
    const NAME: &'static str = "connections";
    const CHANGES: &'static [(&'static str, &'static str)] = &[
        (PLEXUS, "policies.set"),
        // "Always allow" for one tool. With `email` in its body the same change makes a rule about mail, and this page never sends that: such
        // a rule has to name the account, and it's made on the approval card of the email itself.
        (PLEXUS, "rules.add"),
        (PLEXUS, "connections.tools.approve"),
        (PLEXUS, "connections.tools.set"),
        (PLEXUS, "connections.ask_for_access.set"),
    ];
    // The rules and the history name mail addresses of other people, and a kept "Allow" would look as if it still counted.
    const KEEPS: usize = 0;
    type Open = ConnectionsAt;
    type Input = OnConnections;
    type Page = ConnectionsPage;

    // It needs no chance: a change that may have run isn't sent again, and the next list says what became of it.
    fn new(_: Random) -> Self {
        Self::new_reader()
    }

    fn hears(
        &mut self,
        event: Event<ConnectionsAt, OnConnections>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut orders = self.reads(event, facts, now);
        self.asks_for_the_rules(&mut orders);
        self.shows(facts, &mut orders);
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        let ends = |its: &&Reading| its.asked.is_none() || its.is_for_a_change;
        let waiting = self.readings.iter().filter(ends);
        waiting.map(|its| its.until).chain(self.waited_at).min()
    }

    /// A call can wait for its turn or for a session, and what the person has signed can be something else meanwhile.
    fn may_dispatch(&self, number: Number) -> bool {
        match self.numbers.get(number) {
            Some(Ordered::Change(id)) => self.rules.may_dispatch(*id),
            _ => true,
        }
    }

    fn begin_dispatch(&mut self, number: Number, now: Now) -> phone_feature::Dispatch {
        use phone_connections::SendOn;
        use phone_feature::Dispatch;
        match self.numbers.get(number) {
            Some(Ordered::Change(id)) => match self.rules.send_on(*id, now.steady) {
                Some(SendOn::Pairing) => Dispatch::Paired,
                Some(SendOn::Session(session)) => Dispatch::Only(session),
                None => Dispatch::Refuse,
            },
            // Publication follows a confirmed addition, not a pending decision on that session.
            Some(Ordered::Publish(_)) => Dispatch::Paired,
            _ => Dispatch::Refuse,
        }
    }
}
