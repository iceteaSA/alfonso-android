//! The links to one computer, one after the other, and the sessions in them.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::pin::pin;
use std::sync::Arc;

use cortexkit_fed_client::{
    AppliedCatalog, AppliedOperation, AwayReason, CoordinatorError, LeafDialConfig, LinkCheck,
    LinkStatus, OperationDelivery, OperationKind, OriginSession, ReconnectingSession,
};
use futures_util::StreamExt as _;
use futures_util::stream::FuturesUnordered;
use phone_core::{Announced, Away, Carries, LinkId, Report, SessionId};
use phone_store::LibraryStore;
use phone_wire::operations::{Kind, OPERATIONS};
use phone_wire::services::{
    BUDGET_SCREEN, COLLICULUS, OCCIPITAL, PERSON_WROTE, PREFRONTAL, ServiceWords, WAKES_SLEEPING,
    WORKER_CONTROL,
};
use phone_wire::{ATTACHMENT_APPEND, MEDIA_APPEND, UPLOAD_CHUNK};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time::{Instant, sleep_until};

use crate::account;
use crate::changes::SERVICES_START;
use crate::computer::{Computer, Session, Shared, closed, lock, since};
use crate::offers;
use crate::record::{Lacks, Line, LinkLine};
use crate::roster::Roster;

/// The largest answer that the phone takes. No service sends more than a little less than this.
///
/// **It must never become smaller in a later version of the app,** only larger. When the answer to a change is lost with its connection,
/// the phone asks for it again in the next one, perhaps after an update. If it's longer than what the phone takes by then, the
/// computer can't hand it over any more, and it stays open for good: the computer has to keep it with everything after it, until its
/// record is full and it refuses every new change of this phone.
const LARGEST_ANSWER: u64 = 4 * 1024 * 1024;

/// What the task of the links has to do.
#[derive(Clone, Debug)]
pub(crate) enum LinkOrder {
    Open(LinkId),
    Close(LinkId),
    Check(LinkId),
    /// The account's list, the store or the phone's own networks may be others now.
    Whereabouts,
}

type Link = ReconnectingSession<LibraryStore>;

/// How far a link is.
enum Stage {
    /// The library is making a session.
    Waiting,
    /// There is one, and its first list of operations isn't there yet. Until then it takes no call, so it's no session for
    /// the work loop.
    WithoutList(OriginSession),
    Up(Arc<Session>, Offers),
    /// The session takes nothing new and isn't closed yet. The next one can't come before that, and the library would give
    /// out this one again.
    Leaving(OriginSession),
    /// The link has ended for good.
    Over,
}

/// What happens next in a stage.
enum Step {
    Session(OriginSession),
    Over,
    Stopped,
    List(OriginSession, AppliedCatalog),
    OtherList(AppliedCatalog),
    /// Nothing more was added for so long that every service must have started.
    Settled,
    Lost,
    Closed,
}

/// The operations that a computer offers.
struct Offers {
    /// The number of the list. It's a new one after each restart of any service.
    generation: u64,
    names: BTreeSet<(String, String)>,
    words: ServiceWords,
    /// What one call can bring of a file, for each kind that the computer takes.
    carries: Vec<Carries>,
    lacks: Lacks,
    /// From then on, what isn't in the list isn't there. Until then one of the services may still be starting. `None` when that was
    /// said.
    settles: Option<Instant>,
}

impl Offers {
    fn of(list: &AppliedCatalog) -> Self {
        let names = list.modules.iter().flat_map(|module| {
            (module.operations.iter())
                .map(|operation| (module.module_id.clone(), operation.name.clone()))
        });
        let find = |service: &str, name: &str| {
            let modules = list.modules.iter();
            let its = modules.filter(|module| module.module_id == service);
            let mut its = its.flat_map(|module| &module.operations);
            its.find(|operation| operation.name == name)
        };
        let files = find(OCCIPITAL, UPLOAD_CHUNK);
        let files = files.and_then(|operation| operation.payload_max_bytes);
        // One that says nothing about the bytes takes the photo all the same, as a text.
        let photos = find(PREFRONTAL, ATTACHMENT_APPEND);
        let photos = photos.map(|operation| operation.payload_max_bytes);
        let recordings = find(COLLICULUS, MEDIA_APPEND);
        let recordings = recordings.map(|operation| operation.payload_max_bytes);
        let carries = (files.map(Carries::FilesForChats).into_iter())
            .chain(photos.map(Carries::PhotosForQuestions))
            .chain(recordings.map(Carries::Recordings));
        let words = list.modules.iter().filter_map(|module| {
            let words: BTreeSet<_> = module
                .provides
                .iter()
                .filter(|word| {
                    matches!(
                        word.as_str(),
                        WAKES_SLEEPING | PERSON_WROTE | WORKER_CONTROL | BUDGET_SCREEN
                    )
                })
                .cloned()
                .collect();
            (!words.is_empty()).then(|| (module.module_id.clone(), words))
        });
        Self {
            generation: list.generation,
            names: names.collect(),
            words: words.collect(),
            carries: carries.collect(),
            lacks: lacks(list),
            settles: Some(Instant::now() + SERVICES_START),
        }
    }

    /// What the features hear of this session. All of it is asked of the session itself, never of the one before: the computer can have
    /// been updated in between, or have the second key exchange switched off.
    fn announced(&self, session: &Session) -> Announced {
        Announced {
            offers: self.known(),
            reviews_presence: session.wire.peer_announces_presence_review(),
            marks_presence: session.wire.peer_announces_presence_marks(),
            is_quantum_safe: session.wire.is_quantum_safe(),
        }
    }

    /// What of it this app calls, for the features.
    fn known(&self) -> phone_core::phone_feature::Offers {
        let has = |service: &str, operation: &str| {
            let its = |(name, _): &(&str, _)| *name == operation;
            !self.lacks.services.contains(&service) && !self.lacks.operations.iter().any(its)
        };
        let known = OPERATIONS
            .iter()
            .map(|(service, operation, _)| (*service, *operation));
        let known = known.filter(|(service, operation)| has(service, operation));
        phone_core::phone_feature::Offers::new(known, self.settles.is_none())
    }
}

/// Compares what the app calls with what a computer offers.
fn lacks(list: &AppliedCatalog) -> Lacks {
    let offered: HashMap<(&str, &str), Kind> = (list.modules.iter())
        .flat_map(|module| {
            let of_module = module.operations.iter();
            of_module.map(|its| ((&*module.module_id, &*its.name), kind_of(its)))
        })
        .collect();
    let mut services: BTreeMap<&'static str, Vec<_>> = BTreeMap::new();
    for &(service, operation, kind) in OPERATIONS {
        let its = offered.get(&(service, operation)).copied();
        let of_service = services.entry(service).or_default();
        of_service.push((operation, its, its == Some(kind)));
    }
    let mut lacks = Lacks::default();
    for (service, its) in services {
        if its.iter().all(|(_, offered, _)| offered.is_none()) {
            lacks.services.push(service);
            continue;
        }
        let others = its.into_iter().filter(|(.., is_right)| !is_right);
        let others = others.map(|(operation, offered, _)| (operation, offered));
        lacks.operations.extend(others);
    }
    lacks
}

fn kind_of(operation: &AppliedOperation) -> Kind {
    match (operation.delivery, operation.kind) {
        (OperationDelivery::Watch, _) => Kind::Watch,
        (OperationDelivery::Unary, OperationKind::Query) => Kind::Question,
        (OperationDelivery::Unary, OperationKind::Mutate) => Kind::Change,
    }
}

/// Does everything about the links of one computer in the order in which it's ordered. So a new link never begins before the
/// old one has said goodbye: the library allows only one at a time.
pub(crate) async fn run(
    shared: Arc<Shared>,
    computer: Arc<Computer>,
    mut orders: UnboundedReceiver<LinkOrder>,
) {
    let mut next = orders.recv().await;
    while let Some(order) = next {
        next = match order {
            LinkOrder::Open(link) => one_link(&shared, &computer, link, &mut orders).await,
            // About a link that is closed.
            _ => orders.recv().await,
        };
    }
}

/// One link from its beginning to its goodbye. Returns the order that comes after it.
async fn one_link(
    shared: &Arc<Shared>,
    computer: &Arc<Computer>,
    id: LinkId,
    orders: &mut UnboundedReceiver<LinkOrder>,
) -> Option<LinkOrder> {
    let keys = shared.keys().await?;
    // Read now, because the computer may have been paired a moment ago.
    let roster = shared.with_store(Roster::read).await.and_then(Result::ok);
    let saved = roster
        .as_ref()
        .and_then(|its| its.computers.get(&computer.key));
    let pairing = saved.map(|its| its.pairing);
    let mut removed = saved.is_some_and(|its| its.removed_by_computer);
    let mut away = if removed {
        Some(Away::RemovedByComputer)
    } else if roster.is_none() {
        Some(Away::Failed)
    } else {
        None
    };
    if away.is_some() {
        shared.outlet.tell(Report::LinkAway(id, away));
    }
    let mut addresses = roster.as_ref().map_or_else(
        || shared.addresses_of(&computer.key),
        |its| shared.addresses_in(its, &computer.key),
    );
    let made = shared.library.reconnect_leaf(LeafDialConfig {
        identity: keys.pair.clone(),
        device_name: lock(&shared.device_name).clone(),
        app_version: lock(&shared.app_version).clone(),
        peer: computer.peer,
        direct: addresses.clone(),
        relay: Some((shared.relay.clone(), keys.pair.clone())),
        max_body_bytes: LARGEST_ANSWER,
    });
    // It refuses only after its end, which comes after that of this task.
    let Ok(link) = made else {
        shared.tasks.fail("the library makes no link".to_owned());
        return None;
    };
    let note = |line| shared.note(Line::Link(computer.number, line));
    note(LinkLine::Opened);

    let mut status = LinkStatus::Connecting;
    let mut stage = Stage::Waiting;
    let mut checks = FuturesUnordered::new();
    let mut is_refused = false;
    let next = loop {
        // The order matters. The state goes before the session, so that a restart is told before the session after it.
        tokio::select! {
            biased;
            order = orders.recv() => match order {
                Some(LinkOrder::Close(its)) if its == id => break Next::Any,
                Some(LinkOrder::Close(_)) => {}
                // The work loop never has two links to one computer.
                Some(LinkOrder::Open(other)) => break Next::This(LinkOrder::Open(other)),
                Some(LinkOrder::Check(its)) if its == id => {
                    let session = match &stage {
                        Stage::Up(session, _) => Some(session.id),
                        _ => None,
                    };
                    checks.push(check(link.clone(), session));
                }
                Some(LinkOrder::Check(_)) => {}
                Some(LinkOrder::Whereabouts) => {
                    // The library leaves out what isn't new. The record has to do so, too.
                    let others = shared.addresses_of(&computer.key);
                    if others != addresses {
                        note(LinkLine::Addresses(others.iter().count()));
                        addresses = others;
                        link.update_direct_candidates(addresses.clone());
                    }
                }
                None => break Next::None,
            },
            new = link.wait_for_status_change(&status) => {
                note(LinkLine::Is(word_for(&new)));
                let was_removed = removed;
                match &new {
                    LinkStatus::Connected => removed = false,
                    LinkStatus::Away(AwayReason::RemovedByComputer) => removed = true,
                    _ => {}
                }
                if removed != was_removed {
                    if let Some(pairing) = pairing {
                        let _ = shared.with_store(move |store| store.keep_computer_refusal(pairing, removed)).await;
                    }
                    if removed {
                        account::is_the_phone_in_it(shared);
                    }
                }
                let why = why_away(&new, removed);
                if why != away {
                    away = why;
                    shared.outlet.tell(Report::LinkAway(id, away));
                }
                if let LinkStatus::Ended(reason) = &new
                    && let Some(end) = account::end_for(reason)
                {
                    // Before the end of the link, so that the work loop knows why.
                    shared.account_over(end);
                }
                match &new {
                    LinkStatus::Away(AwayReason::Restarting) => {
                        shared.outlet.tell(Report::Restarting(id));
                    }
                    LinkStatus::Ended(_) if !is_refused => {
                        is_refused = true;
                        shared.outlet.tell(Report::LinkRefused(id));
                        account::is_the_phone_in_it(shared);
                    }
                    LinkStatus::Away(AwayReason::NoCommonVersion(older)) => {
                        let older = account::older_of(*older);
                        shared.outlet.tell(Report::NoCommonVersion(id, older));
                    }
                    LinkStatus::Stopped => {
                        // Nobody here has stopped it. Its own task is gone, and nobody would dial any more.
                        shared.tasks.fail("a link of the library has died".to_owned());
                        return None;
                    }
                    _ => {}
                }
                status = new;
            }
            Some((asked_in, found)) = checks.next(), if !checks.is_empty() => {
                note(LinkLine::Checked(found));
                // Its session may have ended since. Then nobody knows that it's alive.
                if let (LinkCheck::Kept, Stage::Up(session, _)) = (found, &stage)
                    && asked_in == Some(session.id)
                    && !session.is_closed()
                {
                    shared.outlet.tell(Report::LinkAlive(id));
                }
            }
            step = next_step(&stage, &link) => {
                stage = take_step(shared, computer, id, stage, step);
            }
        }
    };
    if let Some(session) = computer.end() {
        note(LinkLine::Down(since(session.since)));
    }
    drop((stage, checks));
    link.close().await;
    note(LinkLine::Closed);
    match next {
        Next::Any => orders.recv().await,
        Next::This(order) => Some(order),
        Next::None => None,
    }
}

fn why_away(status: &LinkStatus, removed: bool) -> Option<Away> {
    Some(match status {
        LinkStatus::Away(AwayReason::NotPaired) => Away::NotPaired,
        _ if removed => Away::RemovedByComputer,
        LinkStatus::Away(AwayReason::ClosedWithoutAnswer) => Away::ClosedWithoutAnswer,
        LinkStatus::Away(AwayReason::AccountUnreachable) => Away::AccountUnreachable,
        LinkStatus::Away(AwayReason::Failed) => Away::Failed,
        _ => return None,
    })
}

/// What comes after a link. Nothing of it happens before the goodbye.
enum Next {
    /// Whatever is ordered next.
    Any,
    This(LinkOrder),
    /// The driver ends.
    None,
}

/// The next thing that happens to the session. It can be given up at any moment and asked for again.
async fn next_step(stage: &Stage, link: &Link) -> Step {
    match stage {
        Stage::Waiting => match link.session().await {
            Ok(session) => Step::Session(session),
            Err(CoordinatorError::Terminal(_)) => Step::Over,
            Err(_) => Step::Stopped,
        },
        Stage::WithoutList(session) => match session.wait_for_catalog_change(None).await {
            Ok(list) => Step::List(session.clone(), list),
            Err(_) => Step::Closed,
        },
        Stage::Up(session, offers) => {
            let mut lost = pin!(session.lost());
            tokio::select! {
                biased;
                () = &mut lost => Step::Lost,
                other = session.wire.wait_for_catalog_change(Some(offers.generation)) => match other {
                    Ok(list) => Step::OtherList(list),
                    Err(_) => Step::Closed,
                },
                () = until(offers.settles) => Step::Settled,
            }
        }
        Stage::Leaving(session) => {
            closed(session).await;
            Step::Closed
        }
        Stage::Over => std::future::pending().await,
    }
}

/// Waits for this moment, or for ever.
async fn until(moment: Option<Instant>) {
    match moment {
        Some(moment) => sleep_until(moment).await,
        None => std::future::pending().await,
    }
}

fn take_step(
    shared: &Arc<Shared>,
    computer: &Arc<Computer>,
    id: LinkId,
    stage: Stage,
    step: Step,
) -> Stage {
    let note = |line| shared.note(Line::Link(computer.number, line));
    let down = || {
        if let Some(session) = computer.end() {
            note(LinkLine::Down(since(session.since)));
            shared.outlet.tell(Report::SessionDown(id));
        }
    };
    match (step, stage) {
        (Step::Session(session), _) => {
            shared.has_heard_a_hello(&computer.key);
            Stage::WithoutList(session)
        }
        // The state of the link says so, too, and that is reported.
        (Step::Over, _) => Stage::Over,
        (Step::Stopped, _) => {
            shared
                .tasks
                .fail("a link of the library has died".to_owned());
            Stage::Over
        }
        (Step::List(wire, list), _) => {
            let session = Arc::new(Session::new(shared.next_session(), wire));
            computer.begin(session.clone());
            note(LinkLine::Up);
            let offers = Offers::of(&list);
            if !offers.words.is_empty() {
                shared
                    .outlet
                    .tell(Report::ServiceWords(session.id, offers.words.clone()));
            }
            shared.outlet.tell(Report::SessionUp(id, session.id));
            offers::is_listed(&session, &offers.names);
            if offers.lacks != Lacks::default() {
                note(LinkLine::Lacks(offers.lacks.clone()));
            }
            for carries in &offers.carries {
                shared.outlet.tell(Report::Carries(id, *carries));
            }
            shared
                .outlet
                .tell(Report::Offers(session.id, offers.announced(&session)));
            offers::begin(shared, computer, &session);
            Stage::Up(session, offers)
        }
        (Step::Settled, Stage::Up(session, mut offers)) => {
            offers.settles = None;
            shared
                .outlet
                .tell(Report::Offers(session.id, offers.announced(&session)));
            Stage::Up(session, offers)
        }
        (Step::OtherList(list), Stage::Up(session, before)) => {
            let offers = Offers::of(&list);
            if offers.words != before.words {
                shared
                    .outlet
                    .tell(Report::ServiceWords(session.id, offers.words.clone()));
            }
            offers::is_listed(&session, &offers.names);
            // The list has a new number whenever any service restarts, and mostly the same operations.
            if offers.names != before.names {
                note(LinkLine::Offers);
                shared.outlet.tell(Report::OperationsChanged(id));
            }
            // Whoever is updated is gone for a moment, so what is missing now may come back.
            if offers.known() != before.known() {
                shared
                    .outlet
                    .tell(Report::Offers(session.id, offers.announced(&session)));
            }
            if offers.lacks != before.lacks {
                note(LinkLine::Lacks(offers.lacks.clone()));
            }
            for carries in &offers.carries {
                if !before.carries.contains(carries) {
                    shared.outlet.tell(Report::Carries(id, *carries));
                }
            }
            Stage::Up(session, offers)
        }
        (Step::Lost, Stage::Up(session, _)) => {
            down();
            Stage::Leaving(session.wire.clone())
        }
        (Step::Closed, stage) => {
            if let Stage::Up(..) = stage {
                down();
            }
            Stage::Waiting
        }
        // Lists and losses are only waited for in a session that is up.
        (Step::OtherList(_) | Step::Settled | Step::Lost, stage) => stage,
    }
}

async fn check(link: Link, session: Option<SessionId>) -> (Option<SessionId>, LinkCheck) {
    (session, link.check_now().await)
}

/// The library's state as a word. The reason of an end can hold a code of the service and nothing else.
fn word_for(status: &LinkStatus) -> String {
    format!("{status:?}")
}

#[cfg(test)]
mod tests {
    use phone_wire::services::CLAUSTRUM;

    use super::*;

    /// A computer refuses every other operation of its vault to a phone, whatever its list says. The computers in `fakes`, against which all
    /// other tests run, refuse nothing of that kind. So without this test only a real phone would find out.
    #[test]
    fn every_computer_lets_a_phone_ask_its_vault_what_this_app_asks() {
        let of_the_vault = OPERATIONS.iter().filter(|its| its.0 == CLAUSTRUM);
        let names: Vec<&str> = of_the_vault.map(|(_, name, _)| *name).collect();
        assert!(names.len() > 20, "{names:?}");
        let refused = names
            .into_iter()
            .filter(|name| !fed_core::profile::PHONE_VAULT_OPERATIONS.contains(name));
        assert_eq!(refused.collect::<Vec<_>>(), [""; 0]);
    }
}
