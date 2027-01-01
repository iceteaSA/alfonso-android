//! What a driver promises to the work loop about signing in, joining the account, pairing and signing out, as one suite for every
//! driver. `promises` has everything else.
//!
//! The driver that talks to real services runs it in the tests of `phone-net`, and the toy driver here. Otherwise the tests of the
//! loop would believe something of the toy that the real one doesn't do.
//!
//! [`Listener`] is a work loop with the real rules of `phone-join`. It remembers what it has ordered, and complains about every
//! report that it couldn't have got from an honest driver.

use std::collections::HashSet;

use phone_core::{AccountEnd, Leaving, Membership, Millis, Order, ProofAnswer, Report, Told};
use phone_devices::Event as News;
use phone_join::{
    Account, Action, Address, Event, Found, JoinId, Joining, LookId, Now, Page, PairingId,
    PairingResult, Phase, Progress, RequestId, Secret, SignInWith,
};

/// A driver for a phone on which the app was opened for the first time, an account service, and a computer of the account.
pub trait JoiningStage {
    /// `needs_approval`: another device has to approve the phone before it belongs to the account.
    fn new(needs_approval: bool) -> Self;
    fn order(&mut self, order: Order);
    /// Lets this much time pass and everything happen that comes of it. Returns what the driver has told since.
    fn run(&mut self, time: Millis) -> Vec<Report>;
    /// Drops the driver and lets ten seconds pass. Returns everything that has come since the drop.
    fn drop_driver(&mut self) -> Vec<Told>;

    /// Nobody can reach the account service for requests, or everybody can again.
    fn service_is_away(&mut self, away: bool);
    /// The code from the last mail.
    fn mailed(&self) -> String;
    /// Another device approves the phone.
    fn approves(&mut self);
    /// The text of a code that the computer shows now.
    fn code(&mut self) -> String;
    /// The person types these words on the computer.
    fn types(&mut self, words: &[String; 4]);
    /// The work loop removes the only paired computer from the store. The driver hears nothing of it.
    fn unpairs(&mut self);
}

/// A pairing as it was told so far.
struct Known {
    pairing: PairingId,
    has_computer: bool,
    /// The last step that was told, counted from 1.
    step: u8,
    has_yes: bool,
    is_cancelled: bool,
}

struct Listener<S> {
    stage: S,
    joining: Option<Joining>,
    now: Now,
    requests: HashSet<RequestId>,
    calls: HashSet<JoinId>,
    looks: HashSet<LookId>,
    pairing: Option<Known>,
    preparing_leave: Option<u64>,
    confirming_leave: Option<u64>,
    /// The phone has asked to leave its account.
    has_left: bool,
    membership: Membership,
    last_result: Option<PairingResult>,
}

impl<S: JoiningStage> Listener<S> {
    fn new(needs_approval: bool) -> Self {
        let mut listener = Self {
            stage: S::new(needs_approval),
            joining: None,
            now: Now {
                steady: 0,
                real: 1_798_000_000_000,
            },
            requests: HashSet::new(),
            calls: HashSet::new(),
            looks: HashSet::new(),
            pairing: None,
            preparing_leave: None,
            confirming_leave: None,
            has_left: false,
            membership: Membership::default(),
            last_result: None,
        };
        listener.run(100);
        assert!(listener.joining.is_some(), "it doesn't say how it stands");
        listener.does(Event::Front);
        listener
    }

    fn page(&self) -> Page {
        self.joining.as_ref().expect("it's there").page()
    }

    fn does(&mut self, event: Event) {
        let joining = self.joining.as_mut().expect("it's there");
        for action in joining.handle(event, self.now) {
            let is_new = match &action {
                Action::Send(request) => self.requests.insert(request.number),
                Action::Join { join, .. }
                | Action::AskAgain { join, .. }
                | Action::Withdraw(join) => self.calls.insert(*join),
                Action::LookAt(look, _) => self.looks.insert(*look),
                Action::Pair { pairing, .. } => {
                    let before = self.pairing.replace(Known {
                        pairing: *pairing,
                        has_computer: false,
                        step: 0,
                        has_yes: false,
                        is_cancelled: false,
                    });
                    before.is_none_or(|before| before.is_cancelled)
                }
                Action::CancelPairing(_) => {
                    self.pairing.as_mut().expect("there is one").is_cancelled = true;
                    true
                }
                Action::AnswerPairing(_, yes) => {
                    self.pairing.as_mut().expect("there is one").has_yes = *yes;
                    true
                }
                // These are for others.
                _ => continue,
            };
            assert!(is_new, "{action:?}: once more");
            self.stage.order(Order::Joining(action));
        }
    }

    fn run(&mut self, time: Millis) {
        let reports = self.stage.run(time);
        self.now.steady += time;
        self.now.real += time;
        for report in reports {
            self.hear(report);
        }
        if self.joining.is_some() {
            self.does(Event::Tick);
        }
    }

    /// Lets the time pass until the page is as it should be.
    fn until(&mut self, is_so: impl Fn(&Page) -> bool) {
        for _ in 0..300 {
            if is_so(&self.page()) {
                return;
            }
            self.run(500);
        }
        panic!("it stays at {:?}", self.page());
    }

    fn hear(&mut self, report: Report) {
        if self.joining.is_none() {
            let Report::Standing(account) = report else {
                panic!("{report:?} came before anybody knows how the phone stands");
            };
            assert_eq!(account, Account::None);
            let record = None;
            let found = Found {
                record,
                account,
                phone_name: "a phone".to_owned(),
            };
            let (joining, _) = Joining::start(found, self.now);
            self.joining = Some(joining);
            return;
        }
        match report {
            Report::Membership(membership) => self.membership = membership,
            Report::PairingWith(pairing, _) => {
                let known = self.known(pairing);
                assert!(!known.has_computer && known.step == 0, "too late");
                known.has_computer = true;
            }
            Report::NewProofKeyWanted { proof, .. } => {
                let answer = Some(ProofAnswer::Chain(vec![b"a certificate".to_vec()]));
                self.stage.order(Order::Proof { proof, answer });
            }
            Report::ProofKeysAreOver => {}
            Report::LeavePrepared(review, end) => {
                assert_eq!(self.preparing_leave.take(), Some(review));
                assert!(end.is_ok(), "preparation failed: {end:?}");
            }
            Report::Left(review, end) => {
                assert_eq!(self.confirming_leave.take(), Some(review));
                assert_eq!(end, Leaving::Gone);
            }
            // The connection to the account can hear of the removal before the answer comes, or after it.
            Report::AccountEnded(AccountEnd::DeviceRemoved) if self.has_left => {}
            Report::Joining(event) => self.hear_of_joining(event),
            // Nobody orders these. They come with a connection to the account's service and with its lists.
            Report::Devices(News::Connected | News::Names(_))
            | Report::AccountComputers(_)
            | Report::OwnName(_) => {}
            other => panic!("{other:?}"),
        }
    }

    fn known(&mut self, pairing: PairingId) -> &mut Known {
        let known = self.pairing.as_mut().filter(|its| its.pairing == pairing);
        known.expect("nobody has begun it, or it has ended")
    }

    fn hear_of_joining(&mut self, event: Event) {
        match &event {
            Event::ListThere => assert!(self.membership.signed_in, "a list of which account?"),
            Event::Answered(number, _) | Event::NotAnswered(number) => {
                assert!(self.requests.remove(number), "{event:?}: once more");
            }
            Event::Joined(number) => {
                assert!(self.calls.remove(number), "{event:?}: once more");
                assert!(self.membership.signed_in, "the membership comes before");
            }
            Event::Pending(number, _) | Event::NotJoined(number, _) | Event::Withdrawn(number) => {
                assert!(self.calls.remove(number), "{event:?}: once more");
                assert!(!self.membership.signed_in, "{event:?}");
            }
            Event::CodeRead(number, _) => {
                assert!(self.looks.remove(number), "{event:?}: once more");
            }
            Event::Pairing(pairing, progress) => {
                let step = match progress {
                    Progress::Connecting { .. } => 1,
                    Progress::GettingReady => 2,
                    Progress::Words(_) => 3,
                    Progress::Granted => 4,
                };
                let known = self.known(*pairing);
                assert!(known.has_computer, "whose pairing is it?");
                assert_eq!(known.step + 1, step, "{event:?}: not in its order");
                known.step = step;
            }
            Event::PairingEnded(pairing, result) => {
                let known = self.known(*pairing);
                let is_paired = *result == PairingResult::Paired;
                assert!(!is_paired || known.has_yes, "paired without a yes");
                self.pairing = None;
                self.last_result = Some(*result);
                let computers = self.membership.computers.len();
                assert_eq!(computers, usize::from(is_paired), "the membership");
            }
            other => panic!("{other:?} isn't the driver's"),
        }
        let has_joined = matches!(event, Event::Joined(_));
        self.does(event);
        if has_joined {
            self.stage.order(Order::Account(true));
        }
    }

    /// Everything that was ordered has ended.
    fn owes_nothing(&mut self) {
        self.run(200_000);
        // A phone that waits for approval has just asked once more.
        self.run(1_000);
        assert!(self.requests.is_empty() && self.calls.is_empty() && self.looks.is_empty());
        let still = self.pairing.as_ref().is_some_and(|its| !its.is_cancelled);
        assert!(!still, "a pairing without an end");
        assert_eq!(self.preparing_leave, None);
        assert_eq!(self.confirming_leave, None);
    }

    fn has_mail(&mut self) {
        let address = Address::new("somebody@example.test");
        self.does(Event::SignIn(SignInWith::Email(address)));
        self.until(|page| matches!(page, Page::EmailCode { .. }));
    }

    fn types_the_code(&mut self) {
        let code = Secret::new(self.stage.mailed());
        self.does(Event::EnterCode(code));
    }

    fn joins(&mut self) {
        self.has_mail();
        self.types_the_code();
        self.until(|page| {
            matches!(
                page,
                Page::NoComputer { .. } | Page::WaitingForApproval { .. }
            )
        });
    }

    /// Brings a pairing up to the question for the person.
    fn is_asked(&mut self) {
        let code = Secret::new(self.stage.code());
        self.does(Event::Scanned(code));
        let phase = |page: &Page| match page {
            Page::Pairing { phase, .. } => Some(phase.clone()),
            _ => None,
        };
        self.until(|page| matches!(phase(page), Some(Phase::Words(_))));
        let Some(Phase::Words(words)) = phase(&self.page()) else {
            unreachable!();
        };
        self.stage.types(&words);
        self.until(|page| phase(page) == Some(Phase::DidItAccept));
    }
}

pub fn what_is_ordered_on_the_whole_way_ends_once<S: JoiningStage>() {
    for needs_approval in [false, true] {
        let mut listener = Listener::<S>::new(needs_approval);
        listener.joins();
        if needs_approval {
            // It's asked again and again meanwhile.
            listener.run(100_000);
            listener.stage.approves();
            listener.until(|page| *page == (Page::NoComputer { after_all: false }));
        }
        listener.is_asked();
        listener.does(Event::Accepted(true));
        listener.run(5_000);
        assert_eq!(listener.last_result, Some(PairingResult::Paired));
        listener.owes_nothing();
    }
}

pub fn what_waits_for_approval_can_be_withdrawn<S: JoiningStage>() {
    let mut listener = Listener::<S>::new(true);
    listener.joins();
    listener.does(Event::StopWaiting);
    listener.until(|page| matches!(page, Page::SignIn { .. }));
    listener.joins();
    assert!(matches!(listener.page(), Page::WaitingForApproval { .. }));
    listener.owes_nothing();
}

pub fn without_a_connection_everything_ends_too<S: JoiningStage>() {
    let mut listener = Listener::<S>::new(true);
    listener.stage.service_is_away(true);
    let address = Address::new("somebody@example.test");
    listener.does(Event::SignIn(SignInWith::Email(address)));
    let trouble = |page: &Page| {
        matches!(
            page,
            Page::SignIn {
                trouble: Some(_),
                ..
            } | Page::EmailCode {
                trouble: Some(_),
                ..
            } | Page::Joining {
                trouble: Some(phone_join::Trouble::NoConnection)
            }
        )
    };
    listener.until(trouble);
    listener.stage.service_is_away(false);
    listener.has_mail();
    listener.stage.service_is_away(true);
    listener.types_the_code();
    listener.until(trouble);
    listener.owes_nothing();
}

pub fn a_pairing_that_is_given_up_ends_only_after_the_yes<S: JoiningStage>() {
    for has_yes in [false, true] {
        let mut listener = Listener::<S>::new(false);
        listener.joins();
        listener.is_asked();
        let pairing = listener.pairing.as_ref().expect("there is one").pairing;
        if has_yes {
            listener.does(Event::Accepted(true));
        }
        // The page can't do that at this step. It's the loop's order that counts here.
        let cancel = Order::Joining(Action::CancelPairing(pairing));
        listener.stage.order(cancel);
        listener
            .pairing
            .as_mut()
            .expect("there is one")
            .is_cancelled = true;
        listener.run(10_000);
        let result = has_yes.then_some(PairingResult::Paired);
        assert_eq!(listener.last_result, result);
        assert_eq!(listener.membership.computers.len(), usize::from(has_yes));
        listener.owes_nothing();
    }
}

/// The work loop has removed a computer and says so. When the same one is paired again, it's a new one, and whoever hears "paired"
/// finds it.
pub fn a_computer_that_was_removed_can_be_paired_again<S: JoiningStage>() {
    let mut listener = Listener::<S>::new(false);
    listener.joins();
    for _ in 0..2 {
        listener.is_asked();
        listener.does(Event::Accepted(true));
        listener.run(5_000);
        assert_eq!(listener.last_result.take(), Some(PairingResult::Paired));
        assert_eq!(listener.membership.computers.len(), 1);
        listener.stage.unpairs();
        listener.stage.order(Order::MembersChanged);
        listener.run(5_000);
        assert_eq!(listener.membership.computers, []);
        assert!(listener.membership.signed_in);
        listener.does(Event::Close);
        listener.does(Event::Computers { any: false });
    }
    // Nothing is new, so nothing is told.
    let before = listener.stage.run(5_000);
    assert!(
        before
            .iter()
            .all(|report| *report == Report::ProofKeysAreOver),
        "{before:?}"
    );
    listener.stage.order(Order::MembersChanged);
    let told = listener.stage.run(5_000);
    let is_new = |report: &Report| matches!(report, Report::Membership(_));
    assert!(!told.iter().any(is_new), "{told:?}");
}

pub fn signing_out_is_answered_once<S: JoiningStage>() {
    let mut listener = Listener::<S>::new(false);
    listener.joins();
    let review = 1;
    listener.preparing_leave = Some(review);
    listener.stage.order(Order::PrepareLeave(review));
    for _ in 0..300 {
        listener.run(500);
        if listener.preparing_leave.is_none() {
            break;
        }
    }
    assert_eq!(listener.preparing_leave, None, "no answer to preparation");
    listener.confirming_leave = Some(review);
    listener.has_left = true;
    listener.stage.order(Order::ConfirmLeave(review));
    listener.owes_nothing();
}

pub fn after_the_drop_nothing_of_it_is_told<S: JoiningStage>() {
    // With a request, a call, and a question to the person under way.
    for step in 0..3 {
        let mut listener = Listener::<S>::new(false);
        match step {
            0 => {
                let address = Address::new("somebody@example.test");
                listener.does(Event::SignIn(SignInWith::Email(address)));
            }
            1 => {
                listener.has_mail();
                listener.types_the_code();
            }
            _ => {
                listener.joins();
                listener.is_asked();
            }
        }
        assert_eq!(listener.stage.drop_driver(), [Told::DriverGone]);
    }
}

/// Makes a test of each promise for one stage.
macro_rules! joining_promises {
    ($stage:ty) => {
        joining_promises!($stage:
            what_is_ordered_on_the_whole_way_ends_once
            what_waits_for_approval_can_be_withdrawn
            without_a_connection_everything_ends_too
            a_pairing_that_is_given_up_ends_only_after_the_yes
            a_computer_that_was_removed_can_be_paired_again
            signing_out_is_answered_once
            after_the_drop_nothing_of_it_is_told
        );
    };
    ($stage:ty: $($promise:ident)*) => {
        $(
            #[test]
            fn $promise() {
                $crate::joining_promises::$promise::<$stage>();
            }
        )*
    };
}
pub(crate) use joining_promises;
