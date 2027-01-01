//! A job of Android's lets the driver tell removed computers that the phone has left, and it's over only when the driver is done with that.

use cortexkit_fed_client::ClientStore as _;
use cortexkit_fed_client::proof::PairingProofOutcome;
use phone_core::phone_changes::Owed;
use phone_core::{
    AccountEnd, DepartureNumber, DepartureWork, End, Error, Kind, OnLeaving, Refused, Report,
    Signal,
};
use phone_store::{DepartureOutcome, DepartureState, ExactPairing, public_key};

use crate::changing::Manner;
use crate::support::{HOUR, MINUTE, SECOND};
use crate::truth::key_of;
use crate::world::{World, at_rest};
use crate::writing::writing;

const FIRST: DepartureNumber = DepartureNumber(1);
const SECOND_ONE: DepartureNumber = DepartureNumber(2);
const THIRTY_DAYS: i64 = 30 * 24 * HOUR;

fn departure_work(world: &World) -> Option<DepartureWork> {
    world.screens.app.as_ref().unwrap().departure_work
}

fn can_remove() -> (World, ExactPairing) {
    let mut world = World::new(1, 1);
    world.departures.holds = true;
    world.comes_to_rest();
    let library = world.net.library().expect("the store is open");
    let computer = public_key(&key_of(0).into()).unwrap();
    let pairing = ExactPairing {
        file_name: library.local_identity().unwrap().incarnation,
        computer,
        number: library.computers().unwrap()[0].pairing,
    };
    let challenge = [42; 32];
    let key = library.offer_proof_key(computer, &challenge).unwrap();
    library
        .settle_proof_key(&challenge, PairingProofOutcome::Accepted)
        .unwrap();
    library
        .remember_pairing_binding(&pairing, "the first pairing")
        .unwrap();
    world.screens.proof_keys.insert(key);
    (world, pairing)
}

fn remove(world: &mut World, step: OnLeaving) -> End {
    let id = world.command_at(0, Kind::Unpair(step));
    world.settle();
    world.screens.ends[&id].clone()
}

fn removed() -> (World, ExactPairing) {
    let (mut world, pairing) = can_remove();
    assert_eq!(remove(&mut world, OnLeaving::Ask), End::Done);
    assert_eq!(remove(&mut world, OnLeaving::Yes), End::Done);
    assert_eq!(departure_work(&world), None, "no job in front");
    world.go_back();
    world.settle();
    assert_eq!(departure_work(&world), Some(DepartureWork::Ready));
    no_messages_wait(&world);
    (world, pairing)
}

#[test]
fn removal_waits_for_confirmation_but_not_for_the_computer() {
    let (mut world, pairing) = can_remove();
    assert_eq!(remove(&mut world, OnLeaving::Ask), End::Done);
    let library = world.net.library().unwrap();
    assert_eq!(library.computers().unwrap().len(), 1);
    assert!(library.list_departures(None).unwrap().is_empty());
    assert_eq!(departure_work(&world), None);
    assert!(world.departures.begun.is_empty());

    world.lose_network();
    assert_eq!(remove(&mut world, OnLeaving::Yes), End::Done);
    assert!(world.screens.app.as_ref().unwrap().computers.is_empty());
    let rows = library.list_departures(None).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].pairing, pairing);
    assert_eq!(rows[0].state, DepartureState::Ready);
    assert!(world.departures.begun.is_empty());
}

#[test]
fn removing_the_last_computer_leaves_departure_work_even_after_a_new_start() {
    let (mut world, pairing) = removed();
    let library = world.net.library().unwrap();
    let rows = library.list_departures(None).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].pairing, pairing);
    assert_eq!(rows[0].state, DepartureState::Ready);
    drop(library);
    world.end_core();
    world.front = false;
    world.open();
    world.settle();
    assert_eq!(departure_work(&world), Some(DepartureWork::Ready));
    no_messages_wait(&world);
}

#[test]
fn a_departure_stops_waiting_when_the_wall_clock_reaches_its_deadline() {
    let (mut world, _) = removed();
    let until = world.net.library().unwrap().list_departures(None).unwrap()[0].expires_at;
    let span = until - world.real();
    assert!((THIRTY_DAYS - MINUTE..=THIRTY_DAYS).contains(&span));
    world.sets_the_clock_ahead(span - 1);
    world.signal(Signal::TimeChanged);
    world.run(0);
    assert_eq!(departure_work(&world), Some(DepartureWork::Ready));
    world.sets_the_clock_ahead(1);
    world.signal(Signal::TimeChanged);
    world.run(0);
    assert_eq!(departure_work(&world), None);
}

#[test]
fn removing_a_computer_with_the_switch_off_keeps_no_departure_or_work() {
    let (mut world, _) = can_remove();
    world.core().departs(false);
    assert_eq!(remove(&mut world, OnLeaving::Ask), End::Done);
    assert_eq!(remove(&mut world, OnLeaving::Yes), End::Done);
    let library = world.net.library().unwrap();
    assert!(library.computers().unwrap().is_empty());
    assert!(library.list_departures(None).unwrap().is_empty());
    world.go_back();
    world.settle();
    no_messages_wait(&world);
    assert_eq!(departure_work(&world), None);
    let job = world.command(Kind::SendWhatWaits);
    world.settle();
    assert!(is_over(&world, job));
    assert!(world.departures.begun.is_empty() && world.departures.stopped.is_empty());
}

#[test]
fn a_failed_explicit_removal_keeps_the_pairing_and_writes_no_departure() {
    let (mut world, _) = can_remove();
    assert_eq!(remove(&mut world, OnLeaving::Ask), End::Done);
    world.core().storage_fails(Some(Error::Full));
    assert_eq!(
        remove(&mut world, OnLeaving::Yes),
        End::Refused(Refused::StorageFull)
    );
    let library = world.net.library().unwrap();
    assert_eq!(library.computers().unwrap().len(), 1);
    assert!(library.list_departures(None).unwrap().is_empty());
    assert_eq!(departure_work(&world), None);
}

#[test]
fn a_job_replies_only_after_the_departure_readiness_has_been_refreshed() {
    for (outcome, still_waits) in [
        (DepartureOutcome::NotDispatched, Some(DepartureWork::Ready)),
        (DepartureOutcome::Unsupported, None),
        (DepartureOutcome::Unknown, None),
        (DepartureOutcome::Confirmed, None),
    ] {
        let (mut world, pairing) = removed();
        let job = world.command(Kind::SendWhatWaits);
        world.run(SECOND);
        assert_eq!(world.departures.begun, [FIRST]);
        let mut before = world.screens.app.as_ref().unwrap().clone();
        let library = world.net.library().unwrap();
        let attempt = library.reserve_departure(&pairing).unwrap().unwrap();
        assert!(library.settle_departure(&attempt, outcome).unwrap());
        attempt.release();
        world.report(Report::Departed(FIRST));
        for _ in 0..100 {
            if is_over(&world, job) {
                break;
            }
            world.does_one_thing();
        }
        assert!(is_over(&world, job));
        assert_eq!(departure_work(&world), still_waits, "{outcome:?}");
        no_messages_wait(&world);
        if outcome == DepartureOutcome::Unknown {
            before.departure_work = None;
            assert_eq!(world.screens.app.as_ref(), Some(&before));
        }
    }
}

#[test]
fn a_round_without_a_job_also_updates_what_waits() {
    let (mut world, pairing) = removed();
    let library = world.net.library().unwrap();
    let attempt = library.reserve_departure(&pairing).unwrap().unwrap();
    library
        .settle_departure(&attempt, DepartureOutcome::Confirmed)
        .unwrap();
    attempt.release();
    world.report(Report::DepartureRoundEnded);
    world.settle();
    assert_eq!(departure_work(&world), None);
}

#[test]
fn the_account_ending_clears_departure_work() {
    let (mut world, _) = removed();
    world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
    world.run(SECOND);
    assert_eq!(world.started_over, 1);
    assert_eq!(departure_work(&world), None);
}

/// The app is closed and nothing waits in it.
fn closed(mut world: World) -> World {
    world.departures.holds = true;
    world.go_back();
    world.run(MINUTE);
    world.end_core();
    world.front = false;
    world
}

fn begins(world: &mut World) -> u64 {
    world.front = false;
    world.open();
    world.job_since = Some(world.now());
    let job = world.command(Kind::SendWhatWaits);
    world.run(SECOND);
    job
}

fn is_over(world: &World, job: u64) -> bool {
    let end = world.screens.ends.get(&job);
    assert!(end.is_none_or(|end| *end == End::Done), "{end:?}");
    end.is_some()
}

fn no_messages_wait(world: &World) {
    let app = world.screens.app.as_ref().expect("the app has its page");
    assert_eq!(
        app.waits, None,
        "no computer of a job is one that was removed"
    );
}

fn waits_for_nobody(world: &World) {
    no_messages_wait(world);
    assert!(world.links_are_closed(), "nothing is connected");
}

#[test]
fn a_job_with_only_a_departure_lasts_as_long_as_that_and_no_longer() {
    let mut world = closed(at_rest(1));
    let job = begins(&mut world);
    assert_eq!(world.departures.begun, [FIRST]);
    world.run(20 * SECOND);
    assert!(!is_over(&world, job), "the driver isn't done");
    waits_for_nobody(&world);
    // An answer to something else is none.
    for other in [0, 2, 7] {
        world.report(Report::Departed(DepartureNumber(other)));
    }
    world.run(0);
    assert!(!is_over(&world, job));
    world.report(Report::Departed(FIRST));
    world.run(0);
    assert!(is_over(&world, job));
    waits_for_nobody(&world);

    // The next job is another occasion. The same answer once more ends nothing.
    let job = world.command(Kind::SendWhatWaits);
    world.report(Report::Departed(FIRST));
    world.run(SECOND);
    assert_eq!(world.departures.begun, [FIRST, SECOND_ONE]);
    assert!(!is_over(&world, job));
    world.report(Report::Departed(SECOND_ONE));
    world.run(HOUR);
    assert!(is_over(&world, job));
    assert_eq!(world.departures.begun, [FIRST, SECOND_ONE]);
    assert_eq!(world.departures.stopped, []);
}

#[test]
fn the_app_switch_lets_a_job_finish_the_removal_after_a_restart() {
    let (mut world, pairing) = removed();
    world.end_core();
    let job = begins(&mut world);
    assert_eq!(world.departures.begun, [FIRST]);
    assert!(!is_over(&world, job));
    waits_for_nobody(&world);

    let library = world.net.library().unwrap();
    let attempt = library.reserve_departure(&pairing).unwrap().unwrap();
    assert!(
        library
            .settle_departure(&attempt, DepartureOutcome::Confirmed)
            .unwrap()
    );
    attempt.release();
    world.report(Report::Departed(FIRST));
    world.settle();
    assert!(is_over(&world, job));
    assert_eq!(departure_work(&world), None);
    assert!(world.departures.stopped.is_empty());
    waits_for_nobody(&world);
}

/// A message is on its way, too, and neither of the two ends the job for the other one.
#[test]
fn a_job_with_other_work_tells_them_once_beside_it() {
    let late = |departs_first: bool| {
        let mut world = writing(1, 1, 13);
        world.lose_network();
        world.owe(0, Owed::NoticeRead { notice: 7 });
        world.sends(0, "I'm late".into(), Vec::new());
        world.run(SECOND);
        let mut world = closed(world);
        world.change_network(0);
        world.manners.insert(0, Manner::Slow(20 * SECOND));
        let job = begins(&mut world);
        // A second command joins the same job.
        let other = world.command(Kind::SendWhatWaits);
        world.run(SECOND);
        assert_eq!(world.departures.begun, [FIRST]);
        if departs_first {
            world.report(Report::Departed(FIRST));
            world.run(SECOND);
            assert!(!is_over(&world, job), "the message is still on its way");
        }
        world.run(30 * SECOND);
        assert_eq!(world.writer.views.arrived.len(), 1);
        assert_eq!(is_over(&world, job), departs_first);
        world.report(Report::Departed(FIRST));
        world.run(0);
        assert!(is_over(&world, job) && is_over(&world, other));
        assert_eq!(world.departures.begun, [FIRST]);
        assert_eq!(world.departures.stopped, []);
    };
    late(true);
    late(false);
}

/// A driver that never answers can't keep the phone awake.
#[test]
fn a_missing_answer_ends_with_the_time_of_the_job() {
    let mut world = closed(at_rest(1));
    let job = begins(&mut world);
    world.run(4 * MINUTE - 4 * SECOND);
    assert_eq!(world.departures.stopped, []);
    world.run(2 * SECOND);
    assert_eq!(
        world.departures.stopped,
        [FIRST],
        "in time to be waited for"
    );
    assert!(!is_over(&world, job));
    world.run(2 * SECOND);
    assert!(is_over(&world, job));
    // Late, and about nothing any more.
    world.report(Report::Departed(FIRST));
    world.run(HOUR);
    assert_eq!(world.departures.begun, [FIRST]);
}

#[test]
fn a_job_that_is_cut_off_waits_a_moment_for_the_attempt_to_end() {
    for answers in [true, false] {
        let mut world = closed(at_rest(1));
        let job = begins(&mut world);
        world.core().signal(Signal::WorkEnds);
        world.run(0);
        assert_eq!(world.departures.stopped, [FIRST]);
        world.run(SECOND);
        assert!(!is_over(&world, job), "the attempt may still run");
        if answers {
            world.report(Report::Departed(FIRST));
            world.run(0);
        } else {
            world.run(SECOND);
        }
        assert!(is_over(&world, job));
        world.run(HOUR);
        assert_eq!(world.departures.begun, [FIRST]);
        assert_eq!(world.departures.stopped, [FIRST]);
    }
}

/// The app is open again, so its connections stay, and whatever runs in the driver may end by itself.
#[test]
fn a_person_who_comes_back_ends_the_job_and_not_the_attempt() {
    let mut world = closed(at_rest(1));
    let job = begins(&mut world);
    world.go_front();
    world.run(0);
    assert!(is_over(&world, job));
    assert_eq!(world.departures.stopped, []);
    world.report(Report::Departed(FIRST));
    world.run(MINUTE);
    assert_eq!(world.departures.begun, [FIRST]);
}

/// The driver goes with the account, and with it the attempt. Until it's gone, nobody says that the job is over. After it the whole core is
/// replaced, which ends every job without a reply.
#[test]
fn an_account_that_ends_in_a_job_ends_the_driver_first() {
    let mut world = closed(at_rest(1));
    let job = begins(&mut world);
    world.net.never_ends(true);
    world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
    world.run(3 * SECOND);
    assert!(!is_over(&world, job), "the driver is still there");

    let mut world = closed(at_rest(1));
    begins(&mut world);
    world.report(Report::AccountEnded(AccountEnd::DeviceRemoved));
    world.run(SECOND);
    assert_eq!(world.started_over, 1);
    assert_eq!(
        world.departures.stopped,
        [],
        "it was dropped, and that's more"
    );
}
